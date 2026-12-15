// src/modules/auth/dto.rs
use crate::modules::identity::users::dto::UserResponse;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct RegisterRequest {
    #[validate(length(min = 3, message = "Name is required"))]
    pub name: String,

    #[validate(email(message = "Invalid email format"))]
    pub email: String,

    #[validate(length(min = 10, max = 128, message = "Password minimal 10 karakter"))]
    pub password: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct LoginRequest {
    #[validate(email(message = "Invalid email format"))]
    pub email: String,
    #[validate(length(min = 1, message = "Password is required"))]
    pub password: String,
}

/// Login-as untuk system_owner / user yayasan 1:
/// foundation_id kosong = kembali ke yayasan asal,
/// 0 = semua yayasan, >0 = yayasan tujuan.
/// role_id membatasi akses seolah login dengan role tersebut
/// di yayasan tujuan.
#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginAsRequest {
    pub foundation_id: Option<i64>,
    pub role_id: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct AuthResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub user: UserResponse,
    /// Yayasan efektif sesi ini (0 = semua yayasan).
    pub foundation_id: i64,
    pub foundation_name: String,
    pub home_foundation_id: i64,
    pub can_cross_foundation: bool,
    pub as_foundation_id: Option<i64>,
    pub as_role: Option<String>,
    pub as_role_id: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct UserInfo {
    pub id: i64,
    pub name: String,
    pub email: String,
}

/// Refresh token boleh dari body (klien API) atau cookie httpOnly
/// (browser); body kosong berarti ambil dari cookie.
#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct RefreshTokenRequest {
    pub refresh_token: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SessionInfo {
    pub session_id: String,
    pub current: bool,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: String,
    pub expires_at: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RefreshTokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TokenRequest {
    pub token: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct EmailRequest {
    #[validate(email(message = "Invalid email format"))]
    pub email: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct ResetPasswordRequest {
    pub token: String,
    #[validate(length(min = 10, max = 128, message = "Password minimal 10 karakter"))]
    pub password: String,
}
