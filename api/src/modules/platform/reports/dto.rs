use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Serialize, ToSchema)]
pub struct WidgetResponse {
    pub id: i64,
    pub foundation_id: i64,
    pub key: String,
    pub title: String,
    pub chart_type: String,
    pub sort_order: i32,
    pub is_active: bool,
    pub role_ids: Vec<i64>,
    pub permission_ids: Vec<i64>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct WidgetRequest {
    #[validate(length(min = 1))]
    pub key: String,
    #[validate(length(min = 1))]
    pub title: String,
    pub chart_type: String,
    pub sort_order: Option<i32>,
    pub is_active: Option<bool>,
    /// Kosong = tampil untuk semua role.
    pub role_ids: Option<Vec<i64>>,
    pub permission_ids: Option<Vec<i64>>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ChartDataset {
    pub label: String,
    pub data: Vec<f64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ChartDataResponse {
    pub key: String,
    pub labels: Vec<String>,
    pub datasets: Vec<ChartDataset>,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct ChartDataQuery {
    pub from: Option<String>,
    pub to: Option<String>,
}
