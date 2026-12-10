// src/modules/auth/handler.rs
use crate::app_state::AppState;
use crate::modules::identity::auth::dto::{
    AuthResponse, LoginAsRequest, LoginRequest, RefreshTokenRequest, RefreshTokenResponse,
    RegisterRequest,
};
use crate::utils::jwt;
use actix_web::HttpRequest;
use crate::utils::response::ApiResponse;
use actix_web::{web, HttpResponse, Responder};
use serde_json::json;
use validator::Validate;

/// Register new user handler
#[utoipa::path(
    post,
    path = "/api/auth/register",
    tag = "auth",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered successfully", body = AuthResponse),
        (status = 400, description = "Validation error"),
        (status = 409, description = "Email already exists")
    )
)]
pub async fn register(
    app_state: web::Data<AppState>,
    payload: web::Json<RegisterRequest>,
) -> impl Responder {
    // Validate input
    if let Err(e) = payload.validate() {
        return HttpResponse::BadRequest().json(json!({
            "success": false,
            "error": format!("Validation error: {}", e)
        }));
    }

    match app_state.auth_service.register(payload.into_inner()).await {
        Ok(response) => HttpResponse::Created().json(ApiResponse::success(response)),
        Err(e) => HttpResponse::BadRequest().json(ApiResponse::<()>::error(e.to_string())),
    }
}

/// Login user handler
#[utoipa::path(
    post,
    path = "/api/auth/login",
    tag = "auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = AuthResponse),
        (status = 400, description = "Validation error"),
        (status = 401, description = "Invalid credentials")
    )
)]
pub async fn login(
    app_state: web::Data<AppState>,
    payload: web::Json<LoginRequest>,
) -> impl Responder {
    // Validate input
    if let Err(e) = payload.validate() {
        return HttpResponse::BadRequest().json(json!({
            "success": false,
            "error": format!("Validation error: {}", e)
        }));
    }

    match app_state.auth_service.login(payload.into_inner()).await {
        Ok(response) => HttpResponse::Ok().json(ApiResponse::success(response)),
        Err(e) => HttpResponse::Unauthorized().json(ApiResponse::<()>::error(e.to_string())),
    }
}

/// Refresh token handler
#[utoipa::path(
    post,
    path = "/api/auth/refresh",
    tag = "auth",
    request_body = RefreshTokenRequest,
    responses(
        (status = 200, description = "Token refreshed successfully", body = RefreshTokenResponse),
        (status = 401, description = "Invalid refresh token")
    )
)]
pub async fn refresh(
    app_state: web::Data<AppState>,
    payload: web::Json<RefreshTokenRequest>,
) -> impl Responder {
    match app_state
        .auth_service
        .refresh_token(payload.refresh_token.clone())
        .await
    {
        Ok(response) => HttpResponse::Ok().json(ApiResponse::success(response)),
        Err(e) => HttpResponse::Unauthorized().json(ApiResponse::<()>::error(e.to_string())),
    }
}

/// Login-as handler: system_owner / user yayasan 1 berpindah konteks
/// yayasan (dan opsional role). Token saat ini diverifikasi manual
/// karena scope /api/auth bersifat publik.
#[utoipa::path(
    post,
    path = "/api/auth/login-as",
    tag = "auth",
    request_body = LoginAsRequest,
    responses(
        (status = 200, description = "Login-as successful", body = AuthResponse),
        (status = 401, description = "Invalid token"),
        (status = 403, description = "Not allowed to cross foundations")
    ),
    security(("bearer_auth" = []))
)]
pub async fn login_as(
    app_state: web::Data<AppState>,
    req: HttpRequest,
    payload: web::Json<LoginAsRequest>,
) -> impl Responder {
    let token = req
        .headers()
        .get(actix_web::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    let claims = match token.and_then(|t| jwt::verify_token(t).ok()) {
        Some(claims) if claims.token_type == "access" => claims,
        _ => {
            return HttpResponse::Unauthorized()
                .json(ApiResponse::<()>::error("Invalid token".to_string()))
        }
    };

    match app_state
        .auth_service
        .login_as(&claims, payload.into_inner())
        .await
    {
        Ok(response) => HttpResponse::Ok().json(ApiResponse::success(response)),
        Err(e) => {
            let status = match e {
                crate::errors::AppError::Forbidden(_) => actix_web::http::StatusCode::FORBIDDEN,
                crate::errors::AppError::Unauthorized(_) => {
                    actix_web::http::StatusCode::UNAUTHORIZED
                }
                _ => actix_web::http::StatusCode::BAD_REQUEST,
            };
            HttpResponse::build(status).json(ApiResponse::<()>::error(e.to_string()))
        }
    }
}
