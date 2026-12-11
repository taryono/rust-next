// api/src/modules/academic/units/mod.rs
// ============================================================================
// mod.rs - Module Entry Point
// ============================================================================
pub mod docs;
pub mod dto;
pub mod handler;
pub mod repository;
pub mod routes;
pub mod searchable;
pub mod service;

pub use repository::UnitRepository;
// pub use routes::configure;
pub use service::UnitService;

// Helper untuk initialize service dengan dependencies
use crate::config::database::Database;

pub fn init_service(db: Database) -> UnitService {
    let repository = UnitRepository::new(db);
    UnitService::new(repository)
}
// File: api/src/modules/academic/units/repository.rs
