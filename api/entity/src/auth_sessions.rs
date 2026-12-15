//! Sesi refresh token: satu baris per refresh token yang diterbitkan.
//! Rotasi menandai baris lama revoked + replaced_by; pemakaian ulang
//! token lama membatalkan seluruh family (indikasi pencurian).

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "auth_sessions")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    /// ID sesi (klaim sid di JWT).
    #[sea_orm(unique)]
    pub session_id: String,
    /// Keluarga token (klaim fam): satu login = satu family,
    /// rotasi refresh tetap di family yang sama.
    pub family_id: String,
    pub user_id: i64,
    pub foundation_id: i64,
    /// SHA-256 hex dari refresh token; token aslinya tidak disimpan.
    #[sea_orm(unique)]
    pub token_hash: String,
    pub token_version: i64,
    pub ip_address: Option<String>,
    #[sea_orm(column_type = "Text", nullable)]
    pub user_agent: Option<String>,
    pub expires_at: DateTimeUtc,
    pub revoked_at: Option<DateTimeUtc>,
    pub replaced_by: Option<String>,
    pub last_used_at: Option<DateTimeUtc>,
    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
