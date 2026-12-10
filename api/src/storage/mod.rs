// api/src/storage/mod.rs
// ============================================================================
// Penyimpanan file upload: server khusus dokumen/gambar/video via SFTP,
// dengan fallback otomatis ke folder lokal (api/uploads) bila SFTP tidak
// dikonfigurasi, tidak merespons (timeout), atau error saat transfer.
//
// Path yang disimpan (mis. di kolom image_path / respons API):
//   - "sftp:users/<uuid>_foto.jpg"   → file ada di server SFTP
//   - "uploads/users/<uuid>_foto.jpg" → file ada di folder lokal
// Prefix itu yang dipakai read()/delete() untuk tahu lokasi file, jadi
// pemanggil tidak perlu peduli file akhirnya tersimpan di mana.
// File lokal hasil fallback bisa dipindah ke SFTP belakangan lewat
// sync_local_to_sftp() (endpoint POST /api/uploads/sync-local).
// ============================================================================
use crate::config::{AppConfig, SftpConfig};
use crate::errors::AppError;
use russh::client;
use russh::keys::{HashAlg, PrivateKeyWithHashAlg, PublicKey};
use russh_sftp::client::SftpSession;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use uuid::Uuid;

const SFTP_PREFIX: &str = "sftp:";
const COPY_BUFFER: usize = 256 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StorageKind {
    Sftp,
    Local,
}

#[derive(Clone, Debug, Serialize)]
pub struct StoredFile {
    /// Path untuk disimpan/dikembalikan ke client (berprefix "sftp:" bila remote).
    pub path: String,
    pub storage: StorageKind,
    pub size: u64,
    /// Terisi bila file jatuh ke lokal karena SFTP bermasalah.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_reason: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SftpHealth {
    pub configured: bool,
    pub reachable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SyncedFile {
    pub from: String,
    pub to: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct SyncReport {
    pub moved: Vec<SyncedFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

struct HostKeyHandler {
    expected_fingerprint: Option<String>,
}

impl client::Handler for HostKeyHandler {
    type Error = russh::Error;

    async fn check_server_key(&mut self, key: &PublicKey) -> Result<bool, Self::Error> {
        let fingerprint = key.fingerprint(HashAlg::Sha256).to_string();
        match &self.expected_fingerprint {
            Some(expected) => {
                let ok = &fingerprint == expected;
                if !ok {
                    log::error!(
                        "Fingerprint host key SFTP tidak cocok: server {fingerprint}, diharapkan {expected}"
                    );
                }
                Ok(ok)
            }
            None => {
                log::debug!("Host key SFTP: {fingerprint}");
                Ok(true)
            }
        }
    }
}

#[derive(Clone)]
pub struct FileStorage {
    config: AppConfig,
}

impl FileStorage {
    pub fn new(config: AppConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    // ------------------------------------------------------------------
    // Simpan file
    // ------------------------------------------------------------------

    /// Simpan file dari memori (mis. foto profil). SFTP dulu, lokal bila gagal.
    pub async fn store_bytes(
        &self,
        module: &str,
        filename: &str,
        bytes: &[u8],
    ) -> Result<StoredFile, AppError> {
        let module = sanitize_module(module);
        let stored_name = format!("{}_{}", Uuid::new_v4(), sanitize_filename(filename));

        if let Some(sftp) = &self.config.sftp {
            match self.sftp_write_bytes(sftp, &module, &stored_name, bytes).await {
                Ok(()) => {
                    return Ok(StoredFile {
                        path: format!("{SFTP_PREFIX}{module}/{stored_name}"),
                        storage: StorageKind::Sftp,
                        size: bytes.len() as u64,
                        fallback_reason: None,
                    });
                }
                Err(reason) => {
                    log::warn!("Upload ke SFTP gagal ({reason}); disimpan lokal sebagai fallback");
                    return self
                        .store_local_bytes(&module, &stored_name, bytes, Some(reason))
                        .await;
                }
            }
        }
        self.store_local_bytes(&module, &stored_name, bytes, None).await
    }

    /// Simpan file dari path lokal (hasil rakitan chunk) secara streaming,
    /// jadi file video besar tidak perlu dimuat penuh ke memori.
    pub async fn store_file(
        &self,
        module: &str,
        filename: &str,
        local_path: &Path,
    ) -> Result<StoredFile, AppError> {
        let module = sanitize_module(module);
        let stored_name = format!("{}_{}", Uuid::new_v4(), sanitize_filename(filename));
        let size = tokio::fs::metadata(local_path)
            .await
            .map(|m| m.len())
            .unwrap_or(0);

        if let Some(sftp) = &self.config.sftp {
            match self.sftp_write_file(sftp, &module, &stored_name, local_path).await {
                Ok(()) => {
                    return Ok(StoredFile {
                        path: format!("{SFTP_PREFIX}{module}/{stored_name}"),
                        storage: StorageKind::Sftp,
                        size,
                        fallback_reason: None,
                    });
                }
                Err(reason) => {
                    log::warn!("Upload ke SFTP gagal ({reason}); disimpan lokal sebagai fallback");
                    return self
                        .store_local_file(&module, &stored_name, local_path, size, Some(reason))
                        .await;
                }
            }
        }
        self.store_local_file(&module, &stored_name, local_path, size, None)
            .await
    }

    async fn store_local_bytes(
        &self,
        module: &str,
        stored_name: &str,
        bytes: &[u8],
        fallback_reason: Option<String>,
    ) -> Result<StoredFile, AppError> {
        let dir = self.config.upload_dir_for(module);
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| AppError::InternalServerError(e.to_string()))?;
        let path = format!("{dir}/{stored_name}");
        tokio::fs::write(&path, bytes)
            .await
            .map_err(|e| AppError::InternalServerError(e.to_string()))?;
        Ok(StoredFile {
            path,
            storage: StorageKind::Local,
            size: bytes.len() as u64,
            fallback_reason,
        })
    }

    async fn store_local_file(
        &self,
        module: &str,
        stored_name: &str,
        local_path: &Path,
        size: u64,
        fallback_reason: Option<String>,
    ) -> Result<StoredFile, AppError> {
        let dir = self.config.upload_dir_for(module);
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| AppError::InternalServerError(e.to_string()))?;
        let path = format!("{dir}/{stored_name}");
        tokio::fs::copy(local_path, &path)
            .await
            .map_err(|e| AppError::InternalServerError(e.to_string()))?;
        Ok(StoredFile {
            path,
            storage: StorageKind::Local,
            size,
            fallback_reason,
        })
    }

    // ------------------------------------------------------------------
    // Baca / hapus
    // ------------------------------------------------------------------

    pub async fn read(&self, stored_path: &str) -> Result<Vec<u8>, AppError> {
        if let Some(remote_rel) = stored_path.strip_prefix(SFTP_PREFIX) {
            let sftp = self.config.sftp.as_ref().ok_or_else(|| {
                AppError::InternalServerError(
                    "File tersimpan di SFTP tetapi konfigurasi SFTP tidak aktif".to_string(),
                )
            })?;
            return self
                .sftp_read(sftp, remote_rel)
                .await
                .map_err(AppError::InternalServerError);
        }
        let local = self.resolve_local_path(stored_path)?;
        tokio::fs::read(&local)
            .await
            .map_err(|_| AppError::NotFoundError(format!("File tidak ditemukan: {stored_path}")))
    }

    /// Hapus best-effort (untuk cleanup orphan); kegagalan hanya di-log.
    pub async fn delete(&self, stored_path: &str) {
        if let Some(remote_rel) = stored_path.strip_prefix(SFTP_PREFIX) {
            if let Some(sftp) = &self.config.sftp {
                if let Err(e) = self.sftp_delete(sftp, remote_rel).await {
                    log::warn!("Gagal menghapus file SFTP {remote_rel}: {e}");
                }
            }
            return;
        }
        if let Ok(local) = self.resolve_local_path(stored_path) {
            let _ = tokio::fs::remove_file(local).await;
        }
    }

    fn resolve_local_path(&self, stored_path: &str) -> Result<PathBuf, AppError> {
        let path = Path::new(stored_path);
        let safe = !stored_path.is_empty()
            && !path.is_absolute()
            && path
                .components()
                .all(|c| matches!(c, std::path::Component::Normal(_)));
        if !safe {
            return Err(AppError::BadRequest("Path file tidak valid".to_string()));
        }
        // Path lama sudah mengandung upload_path ("uploads/users/..."),
        // path tanpa prefix itu dianggap relatif terhadap upload_path.
        let prefix = format!("{}/", self.config.upload_path.trim_end_matches('/'));
        if stored_path.starts_with(&prefix) {
            Ok(PathBuf::from(stored_path))
        } else {
            Ok(PathBuf::from(&self.config.upload_path).join(stored_path))
        }
    }

    // ------------------------------------------------------------------
    // Kesehatan SFTP + sinkronisasi file fallback
    // ------------------------------------------------------------------

    pub async fn sftp_health(&self) -> SftpHealth {
        match &self.config.sftp {
            None => SftpHealth {
                configured: false,
                reachable: false,
                error: None,
            },
            Some(sftp) => match self.connect_sftp(sftp).await {
                Ok(_) => SftpHealth {
                    configured: true,
                    reachable: true,
                    error: None,
                },
                Err(e) => SftpHealth {
                    configured: true,
                    reachable: false,
                    error: Some(e),
                },
            },
        }
    }

    /// Pindahkan semua file lokal (hasil fallback) ke server SFTP.
    /// Mengembalikan pemetaan path lama → path baru agar baris database
    /// yang menunjuk path lama bisa diperbarui pemanggil.
    pub async fn sync_local_to_sftp(&self) -> SyncReport {
        let mut report = SyncReport {
            moved: Vec::new(),
            error: None,
        };
        let Some(sftp_cfg) = &self.config.sftp else {
            report.error = Some("Konfigurasi SFTP tidak aktif".to_string());
            return report;
        };

        let mut files = Vec::new();
        collect_files(Path::new(&self.config.upload_path), &mut files).await;

        if files.is_empty() {
            return report;
        }

        let session = match self.connect_sftp(sftp_cfg).await {
            Ok(s) => s,
            Err(e) => {
                report.error = Some(e);
                return report;
            }
        };

        for local_path in files {
            let Ok(rel) = local_path.strip_prefix(&self.config.upload_path) else {
                continue;
            };
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            let remote_path = format!("{}/{}", sftp_cfg.base_dir, rel_str);
            match upload_local_file(&session, &local_path, &remote_path).await {
                Ok(()) => {
                    let _ = tokio::fs::remove_file(&local_path).await;
                    report.moved.push(SyncedFile {
                        from: local_path.to_string_lossy().replace('\\', "/"),
                        to: format!("{SFTP_PREFIX}{rel_str}"),
                    });
                }
                Err(e) => {
                    report.error = Some(format!("Gagal memindahkan {rel_str}: {e}"));
                    break;
                }
            }
        }
        report
    }

    // ------------------------------------------------------------------
    // Operasi SFTP mentah
    // ------------------------------------------------------------------

    /// Connect + auth + buka sesi SFTP, dibatasi timeout konfigurasi.
    /// Inilah pengecekan "SFTP tidak merespons": lewat timeout → Err →
    /// pemanggil jatuh ke penyimpanan lokal.
    async fn connect_sftp(&self, cfg: &SftpConfig) -> Result<SftpSession, String> {
        let timeout = Duration::from_secs(cfg.timeout_secs.max(1));
        let connect = async {
            let client_config = Arc::new(client::Config {
                inactivity_timeout: Some(Duration::from_secs(300)),
                ..Default::default()
            });
            let handler = HostKeyHandler {
                expected_fingerprint: cfg.host_key_fingerprint.clone(),
            };
            let mut session =
                client::connect(client_config, (cfg.host.as_str(), cfg.port), handler)
                    .await
                    .map_err(|e| format!("gagal connect ke {}:{}: {e}", cfg.host, cfg.port))?;

            let auth = if let Some(key_path) = &cfg.key_path {
                let key = russh::keys::load_secret_key(key_path, cfg.key_passphrase.as_deref())
                    .map_err(|e| format!("gagal membaca private key {key_path}: {e}"))?;
                session
                    .authenticate_publickey(
                        &cfg.username,
                        PrivateKeyWithHashAlg::new(Arc::new(key), None),
                    )
                    .await
            } else {
                session
                    .authenticate_password(&cfg.username, cfg.password.as_deref().unwrap_or(""))
                    .await
            }
            .map_err(|e| format!("gagal autentikasi SFTP: {e}"))?;

            if !auth.success() {
                return Err("autentikasi SFTP ditolak (user/password/key salah)".to_string());
            }

            let channel = session
                .channel_open_session()
                .await
                .map_err(|e| format!("gagal membuka channel SSH: {e}"))?;
            channel
                .request_subsystem(true, "sftp")
                .await
                .map_err(|e| format!("gagal meminta subsystem SFTP: {e}"))?;
            SftpSession::new(channel.into_stream())
                .await
                .map_err(|e| format!("gagal memulai sesi SFTP: {e}"))
        };

        match tokio::time::timeout(timeout, connect).await {
            Ok(result) => result,
            Err(_) => Err(format!(
                "server SFTP {}:{} tidak merespons dalam {} detik",
                cfg.host, cfg.port, cfg.timeout_secs
            )),
        }
    }

    async fn sftp_write_bytes(
        &self,
        cfg: &SftpConfig,
        module: &str,
        stored_name: &str,
        bytes: &[u8],
    ) -> Result<(), String> {
        let session = self.connect_sftp(cfg).await?;
        let remote_path = format!("{}/{}/{}", cfg.base_dir, module, stored_name);
        ensure_remote_parent(&session, &remote_path).await?;
        let mut remote = session
            .create(&remote_path)
            .await
            .map_err(|e| format!("gagal membuat file remote {remote_path}: {e}"))?;
        remote
            .write_all(bytes)
            .await
            .map_err(|e| format!("gagal menulis file remote {remote_path}: {e}"))?;
        remote
            .shutdown()
            .await
            .map_err(|e| format!("gagal menutup file remote {remote_path}: {e}"))?;
        Ok(())
    }

    async fn sftp_write_file(
        &self,
        cfg: &SftpConfig,
        module: &str,
        stored_name: &str,
        local_path: &Path,
    ) -> Result<(), String> {
        let session = self.connect_sftp(cfg).await?;
        let remote_path = format!("{}/{}/{}", cfg.base_dir, module, stored_name);
        match upload_local_file(&session, local_path, &remote_path).await {
            Ok(()) => Ok(()),
            Err(e) => {
                // Bersihkan file remote yang mungkin terunggah sebagian.
                let _ = session.remove_file(&remote_path).await;
                Err(e)
            }
        }
    }

    async fn sftp_read(&self, cfg: &SftpConfig, remote_rel: &str) -> Result<Vec<u8>, String> {
        let session = self.connect_sftp(cfg).await?;
        let remote_path = format!("{}/{}", cfg.base_dir, remote_rel);
        let mut remote = session
            .open(&remote_path)
            .await
            .map_err(|e| format!("gagal membuka file remote {remote_path}: {e}"))?;
        let mut buf = Vec::new();
        remote
            .read_to_end(&mut buf)
            .await
            .map_err(|e| format!("gagal membaca file remote {remote_path}: {e}"))?;
        Ok(buf)
    }

    async fn sftp_delete(&self, cfg: &SftpConfig, remote_rel: &str) -> Result<(), String> {
        let session = self.connect_sftp(cfg).await?;
        let remote_path = format!("{}/{}", cfg.base_dir, remote_rel);
        session
            .remove_file(&remote_path)
            .await
            .map_err(|e| format!("gagal menghapus {remote_path}: {e}"))
    }
}

/// Upload satu file lokal ke path remote secara streaming per blok.
async fn upload_local_file(
    session: &SftpSession,
    local_path: &Path,
    remote_path: &str,
) -> Result<(), String> {
    ensure_remote_parent(session, remote_path).await?;
    let mut local = tokio::fs::File::open(local_path)
        .await
        .map_err(|e| format!("gagal membuka file lokal {}: {e}", local_path.display()))?;
    let mut remote = session
        .create(remote_path)
        .await
        .map_err(|e| format!("gagal membuat file remote {remote_path}: {e}"))?;
    let mut buf = vec![0u8; COPY_BUFFER];
    loop {
        let n = local
            .read(&mut buf)
            .await
            .map_err(|e| format!("gagal membaca file lokal: {e}"))?;
        if n == 0 {
            break;
        }
        remote
            .write_all(&buf[..n])
            .await
            .map_err(|e| format!("gagal menulis file remote {remote_path}: {e}"))?;
    }
    remote
        .shutdown()
        .await
        .map_err(|e| format!("gagal menutup file remote {remote_path}: {e}"))?;
    Ok(())
}

/// Buat direktori induk path remote level demi level (abaikan yang sudah ada).
async fn ensure_remote_parent(session: &SftpSession, remote_path: &str) -> Result<(), String> {
    let Some(parent) = remote_path.rsplit_once('/').map(|(p, _)| p) else {
        return Ok(());
    };
    if parent.is_empty() {
        return Ok(());
    }
    let absolute = parent.starts_with('/');
    let mut current = if absolute {
        String::new()
    } else {
        ".".to_string()
    };
    for part in parent.split('/').filter(|p| !p.is_empty() && *p != ".") {
        current = if current.is_empty() {
            format!("/{part}")
        } else {
            format!("{current}/{part}")
        };
        match session.try_exists(&current).await {
            Ok(true) => {}
            Ok(false) => {
                session
                    .create_dir(&current)
                    .await
                    .map_err(|e| format!("gagal membuat direktori remote {current}: {e}"))?;
            }
            Err(e) => return Err(format!("gagal memeriksa direktori remote {current}: {e}")),
        }
    }
    Ok(())
}

/// Kumpulkan semua file di bawah dir (rekursif), lewati folder sesi .tmp.
async fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(mut entries) = tokio::fs::read_dir(dir).await else {
        return;
    };
    while let Ok(Some(entry)) = entries.next_entry().await {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".tmp" {
            continue;
        }
        match entry.file_type().await {
            Ok(t) if t.is_dir() => Box::pin(collect_files(&path, out)).await,
            Ok(t) if t.is_file() => out.push(path),
            _ => {}
        }
    }
}

pub fn sanitize_module(module: &str) -> String {
    let cleaned: String = module
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect::<String>()
        .to_lowercase();
    if cleaned.is_empty() {
        "files".to_string()
    } else {
        cleaned
    }
}

pub fn sanitize_filename(filename: &str) -> String {
    let base = filename
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(filename)
        .trim();
    let cleaned: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let cleaned = cleaned.trim_matches('.').to_string();
    if cleaned.is_empty() {
        "file".to_string()
    } else {
        cleaned
    }
}
