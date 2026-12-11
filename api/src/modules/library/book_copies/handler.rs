// ============================================================================
// src/modules/book_copies/handler.rs - HTTP Handlers
// ============================================================================
use super::dto::{BookCopyResponse, CreateBookCopyRequest, UpdateBookCopyRequest};
use crate::context::service_context::ServiceContext;
use crate::app_state::AppState;
use crate::errors::AppError;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};
use actix_web::{web, HttpResponse};

/// Create student
#[utoipa::path(
    post,
    path = "/api/book_copies",
    request_body = CreateBookCopyRequest,
    responses(
        (status = 201, description = "BookCopy created successfully", body = BookCopyResponse),
        (status = 400, description = "Bad request"),
        (status = 409, description = "Conflict - duplicate name or overlapping dates")
    ),
    tag = "BookCopy "
)]
pub async fn create(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    request: web::Json<CreateBookCopyRequest>,
) -> Result<HttpResponse, AppError> {
    let result = app_state
        .book_copy_service
        .create(&ctx, request.into_inner())
        .await?;
    Ok(HttpResponse::Created().json(result))
}

/// Get student by ID
#[utoipa::path(
    get,
    path = "/api/book_copies/{id}",
    params(
        ("id" = i64, Path, description = "BookCopy ID")
    ),
    responses(
        (status = 200, description = "BookCopy found", body = BookCopyResponse),
        (status = 404, description = "BookCopy not found")
    ),
    tag = "BookCopy "
)]
pub async fn get_by_id(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    id: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let result = app_state
        .book_copy_service
        .get_by_id(&ctx, id.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(result))
}

/// Get all students with pagination
#[utoipa::path(
    get,
    path = "/api/book_copies",
    params(
        ("page" = Option<i64>, Query, description = "Page number (default: 1)"),
        ("per_page" = Option<i64>, Query, description = "Items per page (default: 10, max: 100)"),
        ("search" = Option<String>, Query, description = "Search query"),
        ("sort_by" = Option<String>, Query, description = "Sort field"),
        ("sort_order" = Option<String>, Query, description = "Sort order: asc or desc (default: desc)"),
    ),
    responses(
        (status = 200, description = "List of students", body = PaginatedResponse<BookCopyResponse>)
    ),
    tag = "BookCopy "
)]
pub async fn get_all(
    app_state: web::Data<AppState>,
    query: web::Query<PaginationParams>,
    ctx: ServiceContext,
) -> Result<HttpResponse, AppError> {
    let params = query.into_inner();
    // Untuk admin (semua foundation)
    let result = app_state.book_copy_service.get_all(params, if ctx.foundation_id == 0 { None } else { Some(ctx.foundation_id) }).await?;

    Ok(HttpResponse::Ok().json(result))
}

/// Update student
#[utoipa::path(
    put,
    path = "/api/book_copies/{id}",
    params(
        ("id" = i64, Path, description = "BookCopy ID")
    ),
    request_body = UpdateBookCopyRequest,
    responses(
        (status = 200, description = "BookCopy updated", body = BookCopyResponse),
        (status = 404, description = "BookCopy not found"),
        (status = 409, description = "Conflict")
    ),
    tag = "BookCopy "
)]
pub async fn update(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    id: web::Path<i64>,
    request: web::Json<UpdateBookCopyRequest>,
) -> Result<HttpResponse, AppError> {
    let result = app_state
        .book_copy_service
        .update(&ctx, id.into_inner(), request.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(result))
}

/// Delete student
#[utoipa::path(
    delete,
    path = "/api/book_copies/{id}",
    params(
        ("id" = i64, Path, description = "BookCopy ID")
    ),
    responses(
        (status = 204, description = "BookCopy deleted"),
        (status = 404, description = "BookCopy not found")
    ),
    tag = "BookCopy "
)]
pub async fn delete(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    id: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    app_state.book_copy_service.delete(&ctx, id.into_inner()).await?;
    Ok(HttpResponse::NoContent().finish())
}
