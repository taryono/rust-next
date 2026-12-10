// api/src/modules/academic/rooms/dto.rs
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Serialize, ToSchema)]
pub struct RoomResponse {
    pub id: i64,
    pub foundation_id: i64,
    pub name: String,
    pub unit_id: i64,
    pub room_type_id: i64,
    pub capacity: i32,
    pub is_available: Option<bool>,
    pub created_at: String,
    pub updated_at: String, // ← Tambah ini
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateRoomRequest {
    #[serde(default)]

    /// Diabaikan: foundation_id diambil dari JWT.

    pub foundation_id: Option<i64>,
    #[validate(length(min = 3, max = 100))]
    pub name: String,
    pub unit_id: i64,
    pub room_type_id: i64,
    pub capacity: i32,
    pub is_available: Option<bool>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateRoomRequest {
    #[validate(length(min = 3, max = 100))]
    pub name: Option<String>,
    #[serde(default)]
    /// Diabaikan: foundation_id diambil dari JWT.
    pub foundation_id: Option<i64>,
    pub unit_id: i64,
    pub room_type_id: i64,
    pub capacity: i32,
    pub is_available: Option<bool>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RoomListResponse {
    pub data: Vec<RoomResponse>,
    pub total: i64,
    pub page: u64,
    pub per_page: i64,
    pub total_pages: i64,
}
// Implement From trait untuk convert entity ke response
impl From<entity::rooms::Model> for RoomResponse {
    fn from(model: entity::rooms::Model) -> Self {
        Self {
            id: model.id,
            foundation_id: model.foundation_id,
            name: model.name,
            unit_id: model.unit_id,
            room_type_id: model.room_type_id,
            capacity: model.capacity,
            is_available: model.is_available.map(|ia| ia != 0),
            created_at: model.created_at.to_string(),
            updated_at: model.updated_at.to_string(),
        }
    }
}
impl RoomResponse {
    #[warn(unused_imports)]
    pub fn from_entity(model: entity::rooms::Model) -> Self {
        Self::from(model)
    }
    #[warn(unused_imports)]
    pub fn from_vec(dto: Vec<entity::rooms::Model>) -> Vec<Self> {
        dto.into_iter().map(Self::from).collect()
    }
}
