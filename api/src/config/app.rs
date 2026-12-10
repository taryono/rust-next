// api/src/config/app.rs
use std::env;

/// Konfigurasi server file khusus (dokumen/gambar/video) via SFTP.
/// Aktif bila SFTP_HOST + SFTP_USER + (SFTP_PASSWORD atau SFTP_KEY_PATH) terisi.
/// Bila tidak aktif / server tidak merespons, file disimpan ke `upload_path`
/// lokal (fallback) — lihat crate::storage::FileStorage.
#[derive(Clone, Debug)]
pub struct SftpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: Option<String>,
    pub key_path: Option<String>,
    pub key_passphrase: Option<String>,
    /// Direktori dasar di server SFTP, mis. "/data/files" atau "files"
    /// (relatif terhadap home user SFTP bila tidak diawali '/').
    pub base_dir: String,
    /// Batas waktu connect + auth + buka sesi SFTP (detik).
    /// Lewat dari ini dianggap tidak merespons → fallback lokal.
    pub timeout_secs: u64,
    /// Fingerprint host key yang diharapkan, format "SHA256:....".
    /// Bila diisi, koneksi ditolak bila fingerprint server berbeda.
    pub host_key_fingerprint: Option<String>,
}

impl SftpConfig {
    fn from_env() -> Option<Self> {
        let host = env::var("SFTP_HOST").ok().filter(|v| !v.trim().is_empty())?;
        let username = env::var("SFTP_USER").ok().filter(|v| !v.trim().is_empty())?;
        let password = env::var("SFTP_PASSWORD").ok().filter(|v| !v.is_empty());
        let key_path = env::var("SFTP_KEY_PATH").ok().filter(|v| !v.trim().is_empty());
        if password.is_none() && key_path.is_none() {
            log::warn!(
                "SFTP_HOST/SFTP_USER terisi tetapi SFTP_PASSWORD dan SFTP_KEY_PATH kosong; \
                 penyimpanan SFTP dinonaktifkan, upload disimpan lokal"
            );
            return None;
        }
        Some(Self {
            host,
            port: env::var("SFTP_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(22),
            username,
            password,
            key_path,
            key_passphrase: env::var("SFTP_KEY_PASSPHRASE")
                .ok()
                .filter(|v| !v.is_empty()),
            base_dir: env::var("SFTP_BASE_DIR")
                .unwrap_or_else(|_| "files".to_string())
                .trim_end_matches('/')
                .to_string(),
            timeout_secs: env::var("SFTP_TIMEOUT_SECS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(10),
            host_key_fingerprint: env::var("SFTP_HOST_KEY_FINGERPRINT")
                .ok()
                .filter(|v| !v.trim().is_empty()),
        })
    }
}

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub upload_path: String,
    pub max_upload_size: usize, // dalam bytes
    pub allowed_image_extensions: Vec<String>,
    /// Server file SFTP; None = selalu simpan lokal.
    pub sftp: Option<SftpConfig>,
    /// Ukuran satu chunk upload (bytes), default 2 MB.
    pub chunk_size: usize,
    /// Batas total ukuran file untuk upload chunked (bytes), default 500 MB.
    pub max_chunked_upload_size: usize,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            upload_path: env::var("UPLOAD_PATH").unwrap_or_else(|_| "uploads".to_string()),

            max_upload_size: env::var("MAX_UPLOAD_SIZE_MB")
                .unwrap_or_else(|_| "5".to_string())
                .parse::<usize>()
                .unwrap_or(5)
                * 1024
                * 1024, // convert MB → bytes

            allowed_image_extensions: env::var("ALLOWED_IMAGE_EXTENSIONS")
                .unwrap_or_else(|_| "jpg,jpeg,png,webp".to_string())
                .split(',')
                .map(|s| s.trim().to_lowercase())
                .collect(),

            sftp: SftpConfig::from_env(),

            chunk_size: env::var("UPLOAD_CHUNK_SIZE_MB")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .filter(|mb| *mb > 0)
                .unwrap_or(2)
                * 1024
                * 1024,

            max_chunked_upload_size: env::var("MAX_CHUNKED_UPLOAD_MB")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .filter(|mb| *mb > 0)
                .unwrap_or(500)
                * 1024
                * 1024,
        }
    }

    /// Helper untuk generate path upload per modul
    /// Contoh: app_config.upload_dir_for("users") → "uploads/users"
    pub fn upload_dir_for(&self, module: &str) -> String {
        format!("{}/{}", self.upload_path, module)
    }
}
