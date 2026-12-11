// ============================================================================
// src/modules/borrowings/handler.rs - HTTP Handlers
// ============================================================================
use super::dto::{BorrowingResponse, CreateBorrowingRequest, UpdateBorrowingRequest};
use crate::context::service_context::ServiceContext;
use crate::app_state::AppState;
use crate::errors::AppError;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};
use actix_web::{web, HttpResponse};

/// Create student
#[utoipa::path(
    post,
    path = "/api/borrowings",
    request_body = CreateBorrowingRequest,
    responses(
        (status = 201, description = "Borrowing created successfully", body = BorrowingResponse),
        (status = 400, description = "Bad request"),
        (status = 409, description = "Conflict - duplicate name or overlapping dates")
    ),
    tag = "Borrowing "
)]
pub async fn create(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    request: web::Json<CreateBorrowingRequest>,
) -> Result<HttpResponse, AppError> {
    let result = app_state
        .borrowing_service
        .create(&ctx, request.into_inner())
        .await?;
    Ok(HttpResponse::Created().json(result))
}

/// Get student by ID
#[utoipa::path(
    get,
    path = "/api/borrowings/{id}",
    params(
        ("id" = i64, Path, description = "Borrowing ID")
    ),
    responses(
        (status = 200, description = "Borrowing found", body = BorrowingResponse),
        (status = 404, description = "Borrowing not found")
    ),
    tag = "Borrowing "
)]
pub async fn get_by_id(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    id: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let result = app_state.borrowing_service.get_by_id(&ctx, id.into_inner()).await?;
    Ok(HttpResponse::Ok().json(result))
}

/// Get all students with pagination
#[utoipa::path(
    get,
    path = "/api/borrowings",
    params(
        ("page" = Option<i64>, Query, description = "Page number (default: 1)"),
        ("per_page" = Option<i64>, Query, description = "Items per page (default: 10, max: 100)"),
        ("search" = Option<String>, Query, description = "Search query"),
        ("sort_by" = Option<String>, Query, description = "Sort field"),
        ("sort_order" = Option<String>, Query, description = "Sort order: asc or desc (default: desc)"),
    ),
    responses(
        (status = 200, description = "List of students", body = PaginatedResponse<BorrowingResponse>)
    ),
    tag = "Borrowing "
)]
pub async fn get_all(
    app_state: web::Data<AppState>,
    query: web::Query<PaginationParams>,
    ctx: ServiceContext,
) -> Result<HttpResponse, AppError> {
    let params = query.into_inner();
    // Untuk admin (semua foundation)
    let result = app_state.borrowing_service.get_all(params, if ctx.foundation_id == 0 { None } else { Some(ctx.foundation_id) }).await?;

    Ok(HttpResponse::Ok().json(result))
}

/// Update student
#[utoipa::path(
    put,
    path = "/api/borrowings/{id}",
    params(
        ("id" = i64, Path, description = "Borrowing ID")
    ),
    request_body = UpdateBorrowingRequest,
    responses(
        (status = 200, description = "Borrowing updated", body = BorrowingResponse),
        (status = 404, description = "Borrowing not found"),
        (status = 409, description = "Conflict")
    ),
    tag = "Borrowing "
)]
pub async fn update(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    id: web::Path<i64>,
    request: web::Json<UpdateBorrowingRequest>,
) -> Result<HttpResponse, AppError> {
    let result = app_state
        .borrowing_service
        .update(&ctx, id.into_inner(), request.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(result))
}

/// Delete student
#[utoipa::path(
    delete,
    path = "/api/borrowings/{id}",
    params(
        ("id" = i64, Path, description = "Borrowing ID")
    ),
    responses(
        (status = 204, description = "Borrowing deleted"),
        (status = 404, description = "Borrowing not found")
    ),
    tag = "Borrowing "
)]
pub async fn delete(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    id: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    app_state.borrowing_service.delete(&ctx, id.into_inner()).await?;
    Ok(HttpResponse::NoContent().finish())
}
