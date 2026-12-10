// ============================================================================
// dto.rs - Upload chunked ke server file SFTP (fallback lokal)
// ============================================================================
use crate::storage::{StorageKind, StoredFile, SyncReport};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct InitUploadRequest {
    /// Nama file asli, mis. "ijazah.pdf" / "video-profil.mp4"
    pub filename: String,
    /// Total ukuran file dalam bytes
    pub size: u64,
    /// Folder tujuan per modul, mis. "documents", "gallery", "users".
    /// Default "files".
    pub module: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct InitUploadResponse {
    pub upload_id: String,
    /// Ukuran maksimal satu chunk (bytes)
    pub chunk_size: usize,
    pub total_chunks: u64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ChunkResponse {
    pub upload_id: String,
    pub index: u64,
    pub received_chunks: u64,
    pub total_chunks: u64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompleteUploadResponse {
    /// Path tersimpan: "sftp:<module>/<file>" atau "<upload_path>/<module>/<file>"
    pub path: String,
    /// "sftp" bila masuk server file, "local" bila fallback ke api/uploads
    pub storage: String,
    pub size: u64,
    /// Alasan fallback bila storage = "local" karena SFTP bermasalah
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_reason: Option<String>,
}

impl From<StoredFile> for CompleteUploadResponse {
    fn from(f: StoredFile) -> Self {
        Self {
            path: f.path,
            storage: match f.storage {
                StorageKind::Sftp => "sftp".to_string(),
                StorageKind::Local => "local".to_string(),
            },
            size: f.size,
            fallback_reason: f.fallback_reason,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UploadStatusResponse {
    pub sftp_configured: bool,
    pub sftp_reachable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sftp_error: Option<String>,
    pub local_upload_path: String,
    pub chunk_size: usize,
    pub max_chunked_upload_size: usize,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SyncedFileDto {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SyncLocalResponse {
    pub moved_count: usize,
    pub moved: Vec<SyncedFileDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl From<SyncReport> for SyncLocalResponse {
    fn from(r: SyncReport) -> Self {
        Self {
            moved_count: r.moved.len(),
            moved: r
                .moved
                .into_iter()
                .map(|m| SyncedFileDto {
                    from: m.from,
                    to: m.to,
                })
                .collect(),
            error: r.error,
        }
    }
}
