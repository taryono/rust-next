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


/// Konfigurasi email via Mandrill (Mailchimp Transactional).
/// Aktif bila MANDRILL_API_KEY + MAIL_FROM_EMAIL terisi.
#[derive(Clone, Debug)]
pub struct MandrillConfig {
    pub api_key: String,
    pub from_email: String,
    pub from_name: String,
    /// Basis API; bisa dioverride untuk pengujian (mock server).
    pub api_base: String,
}

impl MandrillConfig {
    fn from_env() -> Option<Self> {
        let api_key = env::var("MANDRILL_API_KEY").ok().filter(|v| !v.trim().is_empty())?;
        let from_email = env::var("MAIL_FROM_EMAIL").ok().filter(|v| !v.trim().is_empty())?;
        Some(Self {
            api_key,
            from_email,
            from_name: env::var("MAIL_FROM_NAME").unwrap_or_else(|_| "Sekolah".to_string()),
            api_base: env::var("MANDRILL_API_BASE")
                .unwrap_or_else(|_| "https://mandrillapp.com/api/1.0".to_string())
                .trim_end_matches('/')
                .to_string(),
        })
    }
}

/// Konfigurasi WhatsApp. Dua provider didukung; yang dipakai
/// ditentukan WHATSAPP_PROVIDER=meta|messagebird (default: meta
/// bila terkonfigurasi, selain itu messagebird).
#[derive(Clone, Debug)]
pub struct WhatsAppConfig {
    pub provider: String,
    // Meta Cloud API
    pub meta_access_token: Option<String>,
    pub meta_phone_number_id: Option<String>,
    pub meta_api_base: String,
    // MessageBird (Bird)
    pub messagebird_access_key: Option<String>,
    pub messagebird_workspace_id: Option<String>,
    pub messagebird_channel_id: Option<String>,
    pub messagebird_api_base: String,
}

impl WhatsAppConfig {
    fn from_env() -> Option<Self> {
        let meta_access_token = env::var("WHATSAPP_META_ACCESS_TOKEN").ok().filter(|v| !v.trim().is_empty());
        let meta_phone_number_id = env::var("WHATSAPP_META_PHONE_NUMBER_ID").ok().filter(|v| !v.trim().is_empty());
        let messagebird_access_key = env::var("MESSAGEBIRD_ACCESS_KEY").ok().filter(|v| !v.trim().is_empty());
        let messagebird_workspace_id = env::var("MESSAGEBIRD_WORKSPACE_ID").ok().filter(|v| !v.trim().is_empty());
        let messagebird_channel_id = env::var("MESSAGEBIRD_CHANNEL_ID").ok().filter(|v| !v.trim().is_empty());
        let meta_ready = meta_access_token.is_some() && meta_phone_number_id.is_some();
        let bird_ready = messagebird_access_key.is_some()
            && messagebird_workspace_id.is_some()
            && messagebird_channel_id.is_some();
        if !meta_ready && !bird_ready {
            return None;
        }
        let provider = env::var("WHATSAPP_PROVIDER")
            .unwrap_or_else(|_| if meta_ready { "meta".into() } else { "messagebird".into() })
            .to_lowercase();
        Some(Self {
            provider,
            meta_access_token,
            meta_phone_number_id,
            meta_api_base: env::var("WHATSAPP_META_API_BASE")
                .unwrap_or_else(|_| "https://graph.facebook.com/v21.0".to_string())
                .trim_end_matches('/')
                .to_string(),
            messagebird_access_key,
            messagebird_workspace_id,
            messagebird_channel_id,
            messagebird_api_base: env::var("MESSAGEBIRD_API_BASE")
                .unwrap_or_else(|_| "https://api.bird.com".to_string())
                .trim_end_matches('/')
                .to_string(),
        })
    }

    pub fn meta_ready(&self) -> bool {
        self.meta_access_token.is_some() && self.meta_phone_number_id.is_some()
    }

    pub fn messagebird_ready(&self) -> bool {
        self.messagebird_access_key.is_some()
            && self.messagebird_workspace_id.is_some()
            && self.messagebird_channel_id.is_some()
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
    /// Email Mandrill; None = belum dikonfigurasi.
    pub mandrill: Option<MandrillConfig>,
    /// WhatsApp Meta/MessageBird; None = belum dikonfigurasi.
    pub whatsapp: Option<WhatsAppConfig>,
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

            mandrill: MandrillConfig::from_env(),
            whatsapp: WhatsAppConfig::from_env(),
        }
    }

    /// Helper untuk generate path upload per modul
    /// Contoh: app_config.upload_dir_for("users") → "uploads/users"
    pub fn upload_dir_for(&self, module: &str) -> String {
        format!("{}/{}", self.upload_path, module)
    }
}
