//! Template email/WhatsApp per yayasan per jenis pesan.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "notification_templates")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub foundation_id: i64,
    /// email | whatsapp
    pub channel: String,
    /// Jenis pesan: verifikasi_registrasi, va_registrasi,
    /// va_uang_pangkal, va_spp, pembayaran_sukses,
    /// reminder_pembayaran, dst (bebas ditambah).
    #[sea_orm(column_name = "type")]
    pub r#type: String,
    pub name: String,
    pub subject: Option<String>,
    #[sea_orm(column_type = "Text")]
    pub body: String,
    /// Nama template terdaftar di Meta/MessageBird (WhatsApp).
    pub provider_template_name: Option<String>,
    pub provider_template_language: Option<String>,
    pub is_active: i8,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
    pub deleted_at: Option<DateTimeUtc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
