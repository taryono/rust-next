// ============================================================================
// service.rs - Sesi upload chunked.
//
// Alur: init → kirim chunk 0..n-1 (boleh urut bebas, boleh diulang untuk
// retry chunk yang gagal) → complete. Chunk disimpan sementara di
// <upload_path>/.tmp/<upload_id>/, lalu saat complete dirakit dan
// diserahkan ke FileStorage (SFTP, atau fallback lokal bila SFTP bermasalah).
// Karena tiap request hanya membawa satu chunk kecil, upload file besar
// tidak timeout dan chunk yang gagal cukup dikirim ulang, bukan dari awal.
// ============================================================================
use super::dto::{ChunkResponse, InitUploadRequest, InitUploadResponse};
use crate::errors::AppError;
use crate::storage::{sanitize_filename, sanitize_module, FileStorage, StoredFile};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

const SESSION_TTL_SECS: u64 = 24 * 60 * 60;

#[derive(Debug, Serialize, Deserialize)]
struct SessionMeta {
    filename: String,
    module: String,
    total_size: u64,
    chunk_size: usize,
    total_chunks: u64,
    user_id: i64,
    created_at_unix: u64,
}

#[derive(Clone)]
pub struct UploadService {
    storage: FileStorage,
}

impl UploadService {
    pub fn new(storage: FileStorage) -> Self {
        Self { storage }
    }

    pub fn storage(&self) -> &FileStorage {
        &self.storage
    }

    fn tmp_root(&self) -> PathBuf {
        PathBuf::from(&self.storage.config().upload_path).join(".tmp")
    }

    fn session_dir(&self, upload_id: &str) -> Result<PathBuf, AppError> {
        // upload_id harus UUID valid agar tidak bisa keluar dari folder sesi.
        Uuid::parse_str(upload_id)
            .map_err(|_| AppError::BadRequest("upload_id tidak valid".to_string()))?;
        Ok(self.tmp_root().join(upload_id))
    }

    async fn load_meta(&self, upload_id: &str, user_id: i64) -> Result<(PathBuf, SessionMeta), AppError> {
        let dir = self.session_dir(upload_id)?;
        let raw = tokio::fs::read(dir.join("meta.json"))
            .await
            .map_err(|_| AppError::NotFoundError("Sesi upload tidak ditemukan".to_string()))?;
        let meta: SessionMeta = serde_json::from_slice(&raw)
            .map_err(|e| AppError::InternalServerError(e.to_string()))?;
        if meta.user_id != user_id {
            return Err(AppError::Forbidden(
                "Sesi upload milik user lain".to_string(),
            ));
        }
        Ok((dir, meta))
    }

    pub async fn init(
        &self,
        user_id: i64,
        req: InitUploadRequest,
    ) -> Result<InitUploadResponse, AppError> {
        let config = self.storage.config();
        if req.filename.trim().is_empty() {
            return Err(AppError::BadRequest("filename wajib diisi".to_string()));
        }
        if req.size == 0 {
            return Err(AppError::BadRequest("size harus lebih dari 0".to_string()));
        }
        if req.size > config.max_chunked_upload_size as u64 {
            return Err(AppError::BadRequest(format!(
                "Ukuran file melebihi batas {} MB",
                config.max_chunked_upload_size / 1024 / 1024
            )));
        }

        self.cleanup_stale_sessions().await;

        let chunk_size = config.chunk_size;
        let total_chunks = req.size.div_ceil(chunk_size as u64);
        let upload_id = Uuid::new_v4().to_string();
        let dir = self.tmp_root().join(&upload_id);
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| AppError::InternalServerError(e.to_string()))?;

        let meta = SessionMeta {
            filename: sanitize_filename(&req.filename),
            module: sanitize_module(req.module.as_deref().unwrap_or("files")),
            total_size: req.size,
            chunk_size,
            total_chunks,
            user_id,
            created_at_unix: now_unix(),
        };
        tokio::fs::write(
            dir.join("meta.json"),
            serde_json::to_vec(&meta).unwrap_or_default(),
        )
        .await
        .map_err(|e| AppError::InternalServerError(e.to_string()))?;

        Ok(InitUploadResponse {
            upload_id,
            chunk_size,
            total_chunks,
        })
    }

    pub async fn save_chunk(
        &self,
        user_id: i64,
        upload_id: &str,
        index: u64,
        data: &[u8],
    ) -> Result<ChunkResponse, AppError> {
        let (dir, meta) = self.load_meta(upload_id, user_id).await?;
        if index >= meta.total_chunks {
            return Err(AppError::BadRequest(format!(
                "index chunk {index} di luar jangkauan (total {})",
                meta.total_chunks
            )));
        }
        let expected = expected_chunk_size(&meta, index);
        if data.len() as u64 != expected {
            return Err(AppError::BadRequest(format!(
                "Ukuran chunk {index} harus {expected} bytes, diterima {} bytes",
                data.len()
            )));
        }
        tokio::fs::write(dir.join(chunk_name(index)), data)
            .await
            .map_err(|e| AppError::InternalServerError(e.to_string()))?;

        Ok(ChunkResponse {
            upload_id: upload_id.to_string(),
            index,
            received_chunks: count_chunks(&dir, meta.total_chunks).await,
            total_chunks: meta.total_chunks,
        })
    }

    pub async fn complete(&self, user_id: i64, upload_id: &str) -> Result<StoredFile, AppError> {
        let (dir, meta) = self.load_meta(upload_id, user_id).await?;

        // Pastikan semua chunk ada sebelum merakit.
        let mut missing = Vec::new();
        for index in 0..meta.total_chunks {
            if !dir.join(chunk_name(index)).exists() {
                missing.push(index);
            }
        }
        if !missing.is_empty() {
            return Err(AppError::BadRequest(format!(
                "Chunk belum lengkap, kurang index: {missing:?}"
            )));
        }

        // Rakit chunk menjadi satu file sementara secara streaming.
        let assembled = dir.join("assembled");
        {
            let mut out = tokio::fs::File::create(&assembled)
                .await
                .map_err(|e| AppError::InternalServerError(e.to_string()))?;
            let mut written: u64 = 0;
            for index in 0..meta.total_chunks {
                let data = tokio::fs::read(dir.join(chunk_name(index)))
                    .await
                    .map_err(|e| AppError::InternalServerError(e.to_string()))?;
                written += data.len() as u64;
                out.write_all(&data)
                    .await
                    .map_err(|e| AppError::InternalServerError(e.to_string()))?;
            }
            out.flush()
                .await
                .map_err(|e| AppError::InternalServerError(e.to_string()))?;
            if written != meta.total_size {
                return Err(AppError::BadRequest(format!(
                    "Total ukuran chunk {written} tidak sama dengan size awal {}",
                    meta.total_size
                )));
            }
        }

        // Serahkan ke FileStorage: SFTP bila bisa, lokal bila SFTP bermasalah.
        let stored = self
            .storage
            .store_file(&meta.module, &meta.filename, &assembled)
            .await;

        let _ = tokio::fs::remove_dir_all(&dir).await;
        stored
    }

    pub async fn cancel(&self, user_id: i64, upload_id: &str) -> Result<(), AppError> {
        let (dir, _meta) = self.load_meta(upload_id, user_id).await?;
        let _ = tokio::fs::remove_dir_all(&dir).await;
        Ok(())
    }

    /// Buang sesi upload yang tidak selesai lebih dari 24 jam.
    async fn cleanup_stale_sessions(&self) {
        let root = self.tmp_root();
        let Ok(mut entries) = tokio::fs::read_dir(&root).await else {
            return;
        };
        let now = now_unix();
        while let Ok(Some(entry)) = entries.next_entry().await {
            let dir = entry.path();
            let Ok(raw) = tokio::fs::read(dir.join("meta.json")).await else {
                continue;
            };
            if let Ok(meta) = serde_json::from_slice::<SessionMeta>(&raw) {
                if now.saturating_sub(meta.created_at_unix) > SESSION_TTL_SECS {
                    let _ = tokio::fs::remove_dir_all(&dir).await;
                }
            }
        }
    }
}

fn chunk_name(index: u64) -> String {
    format!("chunk_{index:06}")
}

fn expected_chunk_size(meta: &SessionMeta, index: u64) -> u64 {
    if index + 1 < meta.total_chunks {
        meta.chunk_size as u64
    } else {
        meta.total_size - (meta.chunk_size as u64 * (meta.total_chunks - 1))
    }
}

async fn count_chunks(dir: &Path, total_chunks: u64) -> u64 {
    let mut count = 0;
    for index in 0..total_chunks {
        if dir.join(chunk_name(index)).exists() {
            count += 1;
        }
    }
    count
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
