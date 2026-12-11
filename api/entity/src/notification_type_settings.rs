//! Pengaturan aktif/nonaktif jenis pengiriman per yayasan.
//! type = '*' berarti berlaku untuk semua jenis pada channel tsb
//! (mis. yayasan menolak semua email).

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "notification_type_settings")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub foundation_id: i64,
    /// email | whatsapp
    pub channel: String,
    #[sea_orm(column_name = "type")]
    pub r#type: String,
    pub is_active: i8,
    /// Alasan bila dinonaktifkan (keuangan, kebijakan yayasan, dst).
    pub reason: Option<String>,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
