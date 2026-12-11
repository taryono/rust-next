use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct SendEmailRequest {
    #[validate(email(message = "Format email tujuan tidak valid"))]
    pub to: String,
    pub to_name: Option<String>,
    #[validate(length(min = 1, message = "Subjek wajib diisi"))]
    pub subject: String,
    /// Isi HTML; bila kosong dipakai text.
    pub html: Option<String>,
    pub text: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct SendWhatsAppRequest {
    /// Nomor tujuan format internasional, contoh 6281234567890.
    #[validate(length(min = 8, message = "Nomor WhatsApp tidak valid"))]
    pub to: String,
    /// Pesan teks (dalam jendela 24 jam untuk Meta).
    pub message: Option<String>,
    /// Nama template (Meta) / template id (MessageBird) untuk pesan
    /// pertama di luar jendela 24 jam.
    pub template_name: Option<String>,
    pub template_language: Option<String>,
    /// Parameter template berurutan.
    pub template_params: Option<Vec<String>>,
    /// Provider pilihan: meta | messagebird (default dari konfigurasi).
    pub provider: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct NotificationStatusResponse {
    pub email_configured: bool,
    pub email_from: Option<String>,
    pub whatsapp_configured: bool,
    pub whatsapp_provider: Option<String>,
    pub whatsapp_meta_ready: bool,
    pub whatsapp_messagebird_ready: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SendNotificationResponse {
    pub log_id: i64,
    pub channel: String,
    pub provider: String,
    pub recipient: String,
    pub status: String,
    pub provider_message_id: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct NotificationLogResponse {
    pub id: i64,
    pub foundation_id: i64,
    pub channel: String,
    pub provider: String,
    pub recipient: String,
    pub subject: Option<String>,
    pub message: String,
    pub status: String,
    pub provider_message_id: Option<String>,
    pub sent_by: Option<i64>,
    pub created_at: String,
}
