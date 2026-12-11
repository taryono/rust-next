// Kalender event sekolah untuk FullCalendar di frontend.
pub mod docs;
pub mod dto;
pub mod handler;
pub mod routes;
pub mod service;

pub use service::CalendarService;

use crate::config::database::Database;

pub fn init_service(db: Database) -> CalendarService {
    CalendarService::new(db)
}
