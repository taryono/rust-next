// api/src/modules/user_profiles/handler.rs
// ============================================================================
// handler.rs - HTTP Handlers
// ============================================================================
use super::dto::{CreateUserProfileRequest, UpdateUserProfileRequest, UserProfileResponse};
use crate::context::service_context::ServiceContext;
use crate::app_state::AppState;
use crate::errors::AppError;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};
use actix_web::{web, HttpResponse};

/// Create user_profile
#[utoipa::path(
    post,
    path = "/api/user_profiles",
    request_body = CreateUserProfileRequest,
    responses(
        (status = 201, description = "UserProfile created successfully", body = UserProfileResponse),
        (status = 400, description = "Bad request"),
        (status = 409, description = "Conflict - duplicate name or overlapping dates")
    ),
    tag = "UserProfile "
)]
pub async fn create(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    request: web::Json<CreateUserProfileRequest>,
) -> Result<HttpResponse, AppError> {
    let result = app_state
        .user_profile_service
        .create(&ctx, request.into_inner())
        .await?;
    Ok(HttpResponse::Created().json(result))
}

/// Get user_profile by ID
#[utoipa::path(
    get,
    path = "/api/user_profiles/{id}",
    params(
        ("id" = i64, Path, description = "UserProfile ID")
    ),
    responses(
        (status = 200, description = "UserProfile found", body = UserProfileResponse),
        (status = 404, description = "UserProfile not found")
    ),
    tag = "UserProfile "
)]
pub async fn get_by_id(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    id: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    let result = app_state
        .user_profile_service
        .get_by_id(&ctx, id.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(result))
}

/// Get all user_profiles with pagination
#[utoipa::path(
    get,
    path = "/api/user_profiles",
    params(
        ("page" = Option<i64>, Query, description = "Page number (default: 1)"),
        ("per_page" = Option<i64>, Query, description = "Items per page (default: 10, max: 100)"),
        ("search" = Option<String>, Query, description = "Search query"),
        ("sort_by" = Option<String>, Query, description = "Sort field"),
        ("sort_order" = Option<String>, Query, description = "Sort order: asc or desc (default: desc)"),
    ),
    responses(
        (status = 200, description = "List of user_profiles", body = PaginatedResponse<UserProfileResponse>)
    ),
    tag = "UserProfile "
)]
pub async fn get_all(
    app_state: web::Data<AppState>,
    query: web::Query<PaginationParams>,
    ctx: ServiceContext,
) -> Result<HttpResponse, AppError> {
    let params = query.into_inner();
    // Untuk admin (semua foundation)
    let result = app_state.user_profile_service.get_all(params, if ctx.foundation_id == 0 { None } else { Some(ctx.foundation_id) }).await?;

    Ok(HttpResponse::Ok().json(result))
}

/// Update user_profile
#[utoipa::path(
    put,
    path = "/api/user_profiles/{id}",
    params(
        ("id" = i64, Path, description = "UserProfile ID")
    ),
    request_body = UpdateUserProfileRequest,
    responses(
        (status = 200, description = "UserProfile updated", body = UserProfileResponse),
        (status = 404, description = "UserProfile not found"),
        (status = 409, description = "Conflict")
    ),
    tag = "UserProfile "
)]
pub async fn update(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    id: web::Path<i64>,
    request: web::Json<UpdateUserProfileRequest>,
) -> Result<HttpResponse, AppError> {
    let result = app_state
        .user_profile_service
        .update(&ctx, id.into_inner(), request.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(result))
}

/// Delete user_profile
#[utoipa::path(
    delete,
    path = "/api/user_profiles/{id}",
    params(
        ("id" = i64, Path, description = "UserProfile ID")
    ),
    responses(
        (status = 204, description = "UserProfile deleted"),
        (status = 404, description = "UserProfile not found")
    ),
    tag = "UserProfile "
)]
pub async fn delete(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    id: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    app_state
        .user_profile_service
        .delete(&ctx, id.into_inner())
        .await?;
    Ok(HttpResponse::NoContent().finish())
}
