// src/modules/auth/handler.rs
use crate::app_state::AppState;
use crate::modules::identity::auth::service::RequestMeta;
use crate::modules::identity::auth::dto::{
    AuthResponse, EmailRequest, LoginAsRequest, LoginRequest, RefreshTokenRequest,
    RefreshTokenResponse, RegisterRequest, ResetPasswordRequest, TokenRequest,
};
use crate::utils::jwt;
use actix_web::HttpRequest;
use crate::utils::response::ApiResponse;
use actix_web::cookie::{Cookie, SameSite};
use actix_web::{web, HttpResponse, Responder};
use serde_json::json;
use validator::Validate;


/// IP + user agent request untuk sesi/audit.
fn meta(req: &HttpRequest) -> RequestMeta {
    RequestMeta {
        ip: req
            .connection_info()
            .realip_remote_addr()
            .map(|s| s.to_string()),
        user_agent: req
            .headers()
            .get(actix_web::http::header::USER_AGENT)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string()),
    }
}

/// Cookie refresh token httpOnly: tidak bisa dibaca JavaScript,
/// hanya dikirim ke /api/auth. Secure aktif bila COOKIE_SECURE=true
/// (produksi HTTPS).
fn refresh_cookie(token: &str) -> Cookie<'static> {
    let secure = std::env::var("COOKIE_SECURE")
        .map(|v| v == "true")
        .unwrap_or(false);
    Cookie::build("refresh_token", token.to_string())
        .path("/api/auth")
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Strict)
        .max_age(actix_web::cookie::time::Duration::seconds(
            jwt::refresh_expiration_secs(),
        ))
        .finish()
}

fn clear_refresh_cookie() -> Cookie<'static> {
    let mut cookie = refresh_cookie("");
    cookie.set_max_age(actix_web::cookie::time::Duration::seconds(0));
    cookie
}

fn bearer_claims(req: &HttpRequest) -> Option<jwt::Claims> {
    let token = req
        .headers()
        .get(actix_web::http::header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))?;
    match jwt::verify_token(token) {
        Ok(claims) if claims.token_type == "access" => Some(claims),
        _ => None,
    }
}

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
    req: HttpRequest,
    payload: web::Json<RegisterRequest>,
) -> impl Responder {
    // Validate input
    if let Err(e) = payload.validate() {
        return HttpResponse::BadRequest().json(json!({
            "success": false,
            "error": format!("Validation error: {}", e)
        }));
    }

    match app_state
        .auth_service
        .register(payload.into_inner(), &meta(&req))
        .await
    {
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
    req: HttpRequest,
    payload: web::Json<LoginRequest>,
) -> impl Responder {
    // Validate input
    if let Err(e) = payload.validate() {
        return HttpResponse::BadRequest().json(json!({
            "success": false,
            "error": format!("Validation error: {}", e)
        }));
    }

    match app_state
        .auth_service
        .login(payload.into_inner(), &meta(&req))
        .await
    {
        Ok(response) => HttpResponse::Ok()
            .cookie(refresh_cookie(&response.refresh_token))
            .json(ApiResponse::success(response)),
        Err(e) => {
            let status = match e {
                crate::errors::AppError::Forbidden(_) => actix_web::http::StatusCode::FORBIDDEN,
                _ => actix_web::http::StatusCode::UNAUTHORIZED,
            };
            HttpResponse::build(status).json(ApiResponse::<()>::error(e.to_string()))
        }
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
    req: HttpRequest,
    payload: Option<web::Json<RefreshTokenRequest>>,
) -> impl Responder {
    // Browser: cookie httpOnly. Klien API: body refresh_token.
    let token = payload
        .and_then(|p| p.into_inner().refresh_token)
        .or_else(|| req.cookie("refresh_token").map(|c| c.value().to_string()));
    let token = match token {
        Some(token) if !token.is_empty() => token,
        _ => {
            return HttpResponse::Unauthorized()
                .json(ApiResponse::<()>::error("Refresh token tidak ada".to_string()))
        }
    };
    match app_state
        .auth_service
        .refresh_token(token, &meta(&req))
        .await
    {
        Ok(response) => HttpResponse::Ok()
            .cookie(refresh_cookie(&response.refresh_token))
            .json(ApiResponse::success(response)),
        Err(e) => HttpResponse::Unauthorized()
            .cookie(clear_refresh_cookie())
            .json(ApiResponse::<()>::error(e.to_string())),
    }
}

/// Logout: cabut family sesi ini + hapus cookie refresh.
pub async fn logout(app_state: web::Data<AppState>, req: HttpRequest) -> impl Responder {
    let claims = bearer_claims(&req);
    let cookie_token = req.cookie("refresh_token").map(|c| c.value().to_string());
    app_state
        .auth_service
        .logout(claims.as_ref(), cookie_token.as_deref(), &meta(&req))
        .await;
    HttpResponse::Ok()
        .cookie(clear_refresh_cookie())
        .json(ApiResponse::success(serde_json::json!({"logged_out": true})))
}

/// Logout semua perangkat: cabut semua sesi + naikkan token_version.
pub async fn logout_all(app_state: web::Data<AppState>, req: HttpRequest) -> impl Responder {
    let claims = match bearer_claims(&req) {
        Some(claims) => claims,
        None => {
            return HttpResponse::Unauthorized()
                .json(ApiResponse::<()>::error("Invalid token".to_string()))
        }
    };
    match app_state.auth_service.logout_all(&claims, &meta(&req)).await {
        Ok(()) => HttpResponse::Ok()
            .cookie(clear_refresh_cookie())
            .json(ApiResponse::success(
                serde_json::json!({"logged_out_all": true}),
            )),
        Err(e) => {
            HttpResponse::InternalServerError().json(ApiResponse::<()>::error(e.to_string()))
        }
    }
}

/// Daftar sesi aktif milik user yang login.
pub async fn sessions(app_state: web::Data<AppState>, req: HttpRequest) -> impl Responder {
    let claims = match bearer_claims(&req) {
        Some(claims) => claims,
        None => {
            return HttpResponse::Unauthorized()
                .json(ApiResponse::<()>::error("Invalid token".to_string()))
        }
    };
    match app_state.auth_service.list_sessions(&claims).await {
        Ok(list) => HttpResponse::Ok().json(ApiResponse::success(list)),
        Err(e) => {
            HttpResponse::InternalServerError().json(ApiResponse::<()>::error(e.to_string()))
        }
    }
}

/// Cabut satu sesi milik user yang login.
pub async fn revoke_session(
    app_state: web::Data<AppState>,
    req: HttpRequest,
    path: web::Path<String>,
) -> impl Responder {
    let claims = match bearer_claims(&req) {
        Some(claims) => claims,
        None => {
            return HttpResponse::Unauthorized()
                .json(ApiResponse::<()>::error("Invalid token".to_string()))
        }
    };
    match app_state
        .auth_service
        .revoke_session(&claims, &path.into_inner(), &meta(&req))
        .await
    {
        Ok(()) => HttpResponse::Ok().json(ApiResponse::success(
            serde_json::json!({"revoked": true}),
        )),
        Err(e) => HttpResponse::NotFound().json(ApiResponse::<()>::error(e.to_string())),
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
        .login_as(&claims, payload.into_inner(), &meta(&req))
        .await
    {
        Ok(response) => HttpResponse::Ok()
            .cookie(refresh_cookie(&response.refresh_token))
            .json(ApiResponse::success(response)),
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

/// Verifikasi email dari tautan di email.
pub async fn verify_email(
    app_state: web::Data<AppState>,
    req: HttpRequest,
    payload: web::Json<TokenRequest>,
) -> impl Responder {
    match app_state
        .auth_service
        .verify_email(&payload.token, &meta(&req))
        .await
    {
        Ok(()) => HttpResponse::Ok().json(ApiResponse::success(
            serde_json::json!({"verified": true}),
        )),
        Err(e) => HttpResponse::BadRequest().json(ApiResponse::<()>::error(e.to_string())),
    }
}

/// Kirim ulang email verifikasi (respons generik).
pub async fn resend_verification(
    app_state: web::Data<AppState>,
    payload: web::Json<EmailRequest>,
) -> impl Responder {
    app_state.auth_service.resend_verification(&payload.email).await;
    HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
        "message": "Jika email terdaftar dan belum terverifikasi, tautan verifikasi telah dikirim."
    })))
}

/// Minta tautan reset password (respons generik).
pub async fn forgot_password(
    app_state: web::Data<AppState>,
    req: HttpRequest,
    payload: web::Json<EmailRequest>,
) -> impl Responder {
    app_state
        .auth_service
        .forgot_password(&payload.email, &meta(&req))
        .await;
    HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
        "message": "Jika email terdaftar, tautan reset password telah dikirim."
    })))
}

/// Atur password baru dari token reset.
pub async fn reset_password(
    app_state: web::Data<AppState>,
    req: HttpRequest,
    payload: web::Json<ResetPasswordRequest>,
) -> impl Responder {
    if let Err(e) = payload.validate() {
        return HttpResponse::BadRequest().json(json!({
            "success": false,
            "error": format!("Validation error: {}", e)
        }));
    }
    match app_state
        .auth_service
        .reset_password(&payload.token, &payload.password, &meta(&req))
        .await
    {
        Ok(()) => HttpResponse::Ok()
            .cookie(clear_refresh_cookie())
            .json(ApiResponse::success(
                serde_json::json!({"reset": true}),
            )),
        Err(e) => HttpResponse::BadRequest().json(ApiResponse::<()>::error(e.to_string())),
    }
}
