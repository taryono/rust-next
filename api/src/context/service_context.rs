// src/context/service_context.rs
use crate::errors::AppError;
use crate::utils::jwt::{is_super_role, Claims};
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

    /// Role efektif sesi ini super admin (system_owner/super_admin/
    /// superadmin), termasuk saat login-as memakai role tersebut.
    /// Login-as role biasa tidak ikut bypass.
    pub fn is_super_admin(&self) -> bool {
        match &self.as_role {
            Some(role) => is_super_role(role),
            None => self.roles.iter().any(|r| is_super_role(r)),
        }
    }

    /// Sedang menampilkan data semua yayasan (login-as foundation_id 0).
    pub fn is_all_foundations(&self) -> bool {
        self.foundation_id == 0
    }

    /// Record yayasan lain tidak boleh diakses lewat id-nya, walau
    /// daftar/create sudah ter-scope yayasan efektif dari JWT.
    /// Mode semua yayasan (foundation_id 0) boleh mengakses semuanya.
    pub fn can_access_foundation(&self, record_foundation_id: i64) -> bool {
        self.is_all_foundations() || self.foundation_id == record_foundation_id
    }

    /// Guard akses per record. Sengaja 404 (bukan 403) supaya
    /// keberadaan record yayasan lain tidak terbocorkan.
    pub fn ensure_foundation_access(
        &self,
        record_foundation_id: i64,
        not_found_message: &str,
    ) -> Result<(), AppError> {
        if self.can_access_foundation(record_foundation_id) {
            Ok(())
        } else {
            Err(AppError::not_found(not_found_message.to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(foundation_id: i64) -> ServiceContext {
        ServiceContext {
            user_id: 1,
            foundation_id,
            roles: Vec::new(),
            permissions: Vec::new(),
            can_cross_foundation: foundation_id == 0,
            home_foundation_id: 1,
            as_foundation_id: None,
            as_role: None,
            as_role_id: None,
        }
    }

    #[test]
    fn record_yayasan_sendiri_boleh() {
        assert!(ctx(2).can_access_foundation(2));
        assert!(ctx(2).ensure_foundation_access(2, "x").is_ok());
    }

    #[test]
    fn record_yayasan_lain_404() {
        assert!(!ctx(2).can_access_foundation(1));
        assert!(ctx(2).ensure_foundation_access(1, "x").is_err());
    }

    #[test]
    fn mode_semua_yayasan_boleh_semua() {
        assert!(ctx(0).can_access_foundation(1));
        assert!(ctx(0).can_access_foundation(2));
    }
}
