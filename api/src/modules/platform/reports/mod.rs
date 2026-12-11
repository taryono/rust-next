// Reporting grafik: widget di database, agregasi per key di kode,
// tampil dibatasi role/permission seperti menu.
pub mod docs;
pub mod dto;
pub mod handler;
pub mod routes;
pub mod service;

pub use service::ReportService;

use crate::config::database::Database;

pub fn init_service(db: Database) -> ReportService {
    ReportService::new(db)
}
