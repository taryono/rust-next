// api/src/modules/menus/dto.rs
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

// ============================================================
// RESPONSE
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MenuResponse {
    pub id: i64,
    pub key: String,
    pub label: String,
    pub foundation_id: i64,
    pub href: Option<String>,
    pub icon: Option<String>,
    pub parent_id: Option<i64>,
    pub sort_order: i16,
    pub menu_context: Option<String>,
    pub is_active: bool,
}

/// Detail menu untuk halaman Kelola Menu, termasuk pembatasan tampilnya.
/// role_ids/permission_ids kosong = menu tampil untuk semua user login.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct MenuDetailResponse {
    #[serde(flatten)]
    pub menu: MenuResponse,
    pub role_ids: Vec<i64>,
    pub permission_ids: Vec<i64>,
}

/// Query GET /api/menus/my-menus?context=bo|portal|onboarding
#[derive(Debug, Clone, Deserialize)]
pub struct MyMenusQuery {
    pub context: Option<String>,
}

// ✅ Fix stack overflow — gunakan Box<MenuTree> untuk children
// agar utoipa tidak generate schema rekursif tanpa batas
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)] // ✅ derive biasa
pub struct MenuTree {
    pub id: i64,
    pub key: String,
    pub label: String,
    pub href: Option<String>,
    pub icon: Option<String>,
    pub sort_order: i16,
    pub menu_context: Option<String>,
    // ✅ ToSchema tidak perlu tahu struktur children untuk swagger
    #[schema(value_type = Vec<Object>)]
    pub children: Vec<Box<MenuTree>>,
}
// ============================================================
// INTERNAL — flat struct sebelum di-build jadi tree
// ============================================================

#[derive(Debug, Clone)]
pub struct FlatMenu {
    pub id: i64,
    pub key: String,
    pub label: String,
    pub href: Option<String>,
    pub icon: Option<String>,
    pub parent_id: Option<i64>,
    pub sort_order: i16,
    pub menu_context: Option<String>,
}

// ============================================================
// REQUEST
// ============================================================

#[derive(Debug, Clone, Deserialize, ToSchema, Validate)]
pub struct CreateMenuRequest {
    #[validate(length(min = 1, message = "Key cannot be empty"))]
    pub key: String,

    #[validate(length(min = 1, message = "Label cannot be empty"))]
    pub label: String,

    pub href: Option<String>,
    pub icon: Option<String>,
    pub parent_id: Option<i64>,  // ✅ tambah untuk nested menu
    pub sort_order: Option<i16>, // ✅ tambah untuk ordering
    /// Portal tujuan: "bo", "portal", "onboarding", atau "global" (semua).
    pub menu_context: Option<String>,
    pub is_active: Option<bool>,
    /// Role yang boleh melihat menu ini; kosong = semua role.
    pub role_ids: Option<Vec<i64>>,
    /// Permission yang disyaratkan; kosong = tanpa syarat permission.
    pub permission_ids: Option<Vec<i64>>,
}

#[derive(Debug, Clone, Deserialize, ToSchema, Validate)]
pub struct UpdateMenuRequest {
    #[validate(length(min = 1, message = "Key cannot be empty"))]
    pub key: Option<String>, // ✅ Optional untuk partial update

    #[validate(length(min = 1, message = "Label cannot be empty"))]
    pub label: Option<String>, // ✅ Optional untuk partial update

    pub href: Option<String>,
    pub icon: Option<String>,
    /// Double-option: field tidak dikirim = tidak diubah,
    /// null eksplisit = jadikan menu root.
    #[serde(default, deserialize_with = "double_option")]
    pub parent_id: Option<Option<i64>>,
    pub sort_order: Option<i16>,
    pub menu_context: Option<String>,
    pub is_active: Option<bool>,
    /// Bila dikirim, mengganti seluruh pembatasan role menu ini.
    pub role_ids: Option<Vec<i64>>,
    /// Bila dikirim, mengganti seluruh pembatasan permission menu ini.
    pub permission_ids: Option<Vec<i64>>,
}

fn double_option<'de, D>(deserializer: D) -> Result<Option<Option<i64>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    serde::Deserialize::deserialize(deserializer).map(Some)
}

// ============================================================
// CONVERSIONS
// ============================================================

impl From<entity::menus::Model> for MenuResponse {
    fn from(model: entity::menus::Model) -> Self {
        Self {
            id: model.id,
            key: model.key,
            label: model.label,
            foundation_id: model.foundation_id,
            href: model.href,
            icon: model.icon,
            parent_id: model.parent_id,
            sort_order: model.sort_order,
            menu_context: model.menu_context,
            is_active: model.is_active != 0,
        }
    }
}

impl From<entity::menus::Model> for FlatMenu {
    fn from(model: entity::menus::Model) -> Self {
        Self {
            id: model.id,
            key: model.key,
            label: model.label,
            href: model.href,
            icon: model.icon,
            parent_id: model.parent_id,
            sort_order: model.sort_order,
            menu_context: model.menu_context,
        }
    }
}
