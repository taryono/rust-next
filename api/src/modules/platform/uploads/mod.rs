// api/src/modules/platform/uploads/mod.rs
// ============================================================================
// mod.rs - Module Entry Point: upload chunked ke server file SFTP
// (fallback lokal) + unduh file. Lihat crate::storage untuk lapisan
// penyimpanannya.
// ============================================================================
pub mod docs;
pub mod dto;
pub mod handler;
pub mod routes;
pub mod service;

pub use service::UploadService;

use crate::storage::FileStorage;

pub fn init_service(storage: FileStorage) -> UploadService {
    UploadService::new(storage)
}
