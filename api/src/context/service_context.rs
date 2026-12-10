// src/context/service_context.rs
use crate::utils::jwt::Claims;
use actix_web::{
    dev::Payload, error::ErrorUnauthorized, Error, FromRequest, HttpMessage, HttpRequest,
};
use futures::future::{ready, Ready};
#[derive(Clone)]
pub struct ServiceContext {
    pub user_id: i64,
    /// Yayasan efektif dari JWT (0 = semua yayasan, khusus
    /// system_owner/yayasan 1 yang sedang login-as semua yayasan).
    /// Inilah satu-satunya sumber foundation_id untuk CRUD;
    /// nilai dari body request tidak dipakai.
    pub foundation_id: i64,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
    pub can_cross_foundation: bool,
    pub home_foundation_id: i64,
    pub as_foundation_id: Option<i64>,
    pub as_role: Option<String>,
    pub as_role_id: Option<i64>,
}

impl From<Claims> for ServiceContext {
    fn from(claims: Claims) -> Self {
        Self {
            user_id: claims.user_id,
            foundation_id: claims.foundation_id,
            roles: claims.roles.clone(),
            permissions: claims.permission_codes(),
            can_cross_foundation: claims.can_cross_foundation,
            home_foundation_id: if claims.home_foundation_id != 0 {
                claims.home_foundation_id
            } else {
                claims.foundation_id
            },
            as_foundation_id: claims.as_foundation_id,
            as_role: claims.as_role.clone(),
            as_role_id: claims.as_role_id,
        }
    }
}

// ← Tambahkan ini
impl FromRequest for ServiceContext {
    type Error = Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let result = req
            .extensions()
            .get::<Claims>()
            .map(|claims| ServiceContext::from(claims.clone()))
            .ok_or_else(|| ErrorUnauthorized("Unauthorized: missing or invalid token"));

        ready(result)
    }
}

impl ServiceContext {
    pub fn user_id(&self) -> i64 {
        self.user_id
    }

    pub fn foundation_id(&self) -> i64 {
        self.foundation_id
    }

    pub fn has_role(&self, role: &str) -> bool {
        self.roles.iter().any(|r| r == role)
    }

    pub fn is_admin(&self) -> bool {
        self.has_role("admin") || self.has_role("super_admin")
    }

    /// Sedang menampilkan data semua yayasan (login-as foundation_id 0).
    pub fn is_all_foundations(&self) -> bool {
        self.foundation_id == 0
    }
}
