use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct EventRequest {
    #[validate(length(min = 1))]
    pub title: String,
    pub description: Option<String>,
    pub unit_id: Option<i64>,
    /// ISO 8601, contoh 2026-12-14T07:00:00+07:00 atau 2026-12-14
    pub start_at: String,
    pub end_at: Option<String>,
    pub all_day: Option<bool>,
    pub category: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct EventExtendedProps {
    pub description: Option<String>,
    pub category: String,
    pub unit_id: Option<i64>,
}

/// Bentuk event persis yang diminta FullCalendar.
#[derive(Debug, Serialize, ToSchema)]
pub struct CalendarEventResponse {
    pub id: i64,
    pub title: String,
    pub start: String,
    pub end: Option<String>,
    #[serde(rename = "allDay")]
    pub all_day: bool,
    pub color: Option<String>,
    #[serde(rename = "extendedProps")]
    pub extended_props: EventExtendedProps,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct EventRangeQuery {
    pub start: Option<String>,
    pub end: Option<String>,
}
