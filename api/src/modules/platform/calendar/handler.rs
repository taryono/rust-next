use super::dto::{EventRangeQuery, EventRequest};
use crate::app_state::AppState;
use crate::context::ServiceContext;
use crate::errors::AppError;
use crate::utils::response::ApiResponse;
use actix_web::{web, HttpResponse, Result};
use validator::Validate;

#[utoipa::path(get, path = "/api/calendar/events", params(EventRangeQuery),
    responses((status = 200, description = "Event format FullCalendar")),
    security(("bearer_auth" = [])), tag = "Calendar")]
pub async fn list_events(app_state: web::Data<AppState>, ctx: ServiceContext, query: web::Query<EventRangeQuery>) -> Result<HttpResponse, AppError> {
    let q = query.into_inner();
    // FullCalendar mengharapkan array langsung, tanpa envelope.
    let events = app_state.calendar_service.list_events(&ctx, q.start, q.end).await?;
    Ok(HttpResponse::Ok().json(events))
}

#[utoipa::path(post, path = "/api/calendar/events", request_body = EventRequest,
    responses((status = 201, description = "Event dibuat")),
    security(("bearer_auth" = [])), tag = "Calendar")]
pub async fn create_event(app_state: web::Data<AppState>, ctx: ServiceContext, body: web::Json<EventRequest>) -> Result<HttpResponse, AppError> {
    let req = body.into_inner();
    req.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    Ok(HttpResponse::Created().json(ApiResponse::success(app_state.calendar_service.create_event(&ctx, req).await?)))
}

#[utoipa::path(put, path = "/api/calendar/events/{id}", request_body = EventRequest,
    responses((status = 200, description = "Event diperbarui")),
    security(("bearer_auth" = [])), tag = "Calendar")]
pub async fn update_event(app_state: web::Data<AppState>, ctx: ServiceContext, path: web::Path<i64>, body: web::Json<EventRequest>) -> Result<HttpResponse, AppError> {
    let req = body.into_inner();
    req.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(app_state.calendar_service.update_event(&ctx, path.into_inner(), req).await?)))
}

#[utoipa::path(delete, path = "/api/calendar/events/{id}",
    responses((status = 200, description = "Event dihapus")),
    security(("bearer_auth" = [])), tag = "Calendar")]
pub async fn delete_event(app_state: web::Data<AppState>, ctx: ServiceContext, path: web::Path<i64>) -> Result<HttpResponse, AppError> {
    app_state.calendar_service.delete_event(&ctx, path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success("Event dihapus")))
}
