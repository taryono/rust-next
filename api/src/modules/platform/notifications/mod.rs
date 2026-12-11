// Modul notifikasi: kirim email via Mandrill, WhatsApp via
// Meta Cloud API / MessageBird, log pengiriman di notification_logs.
pub mod docs;
pub mod dto;
pub mod handler;
pub mod routes;
pub mod searchable;
pub mod service;

pub use service::NotificationService;

use crate::config::database::Database;
use crate::config::AppConfig;

pub fn init_service(db: Database, config: AppConfig) -> NotificationService {
    NotificationService::new(db, config)
}
