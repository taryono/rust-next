// src/modules/auth/service.rs
use crate::modules::identity::permissions::PermissionService;
use crate::{
    errors::AppError,
    modules::identity::auth::{
        dto::{
            AuthResponse, LoginAsRequest, LoginRequest, RefreshTokenResponse, RegisterRequest,
        },
        repository::AuthRepository,
    },
    modules::identity::users::dto::UserResponse,
    utils::{jwt, password},
};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use std::env;

/// Sesi efektif yang dibawa JWT: yayasan efektif (0 = semua yayasan),
/// yayasan asal, hak lintas yayasan, dan login-as yang sedang aktif.
#[derive(Clone)]
struct Session {
    foundation_id: i64,
    home_foundation_id: i64,
    can_cross_foundation: bool,
    as_foundation_id: Option<i64>,
    as_role_id: Option<i64>,
    as_role: Option<String>,
}

impl Session {
    fn home(user_foundation_id: i64, roles: &[String]) -> Self {
        Self {
            foundation_id: user_foundation_id,
            home_foundation_id: user_foundation_id,
            // Lintas yayasan khusus system_owner / user yayasan 1.
            can_cross_foundation: user_foundation_id == 1
                || roles.iter().any(|r| crate::utils::jwt::is_super_role(r)),
            as_foundation_id: None,
            as_role_id: None,
            as_role: None,
        }
    }

    fn from_claims(claims: &jwt::Claims) -> Self {
        Self {
            foundation_id: claims.foundation_id,
            home_foundation_id: if claims.home_foundation_id != 0 {
                claims.home_foundation_id
            } else {
                claims.foundation_id
            },
            can_cross_foundation: claims.can_cross_foundation,
            as_foundation_id: claims.as_foundation_id,
            as_role_id: claims.as_role_id,
            as_role: claims.as_role.clone(),
        }
    }

    fn apply(&self, claims: &mut jwt::Claims) {
        claims.foundation_id = self.foundation_id;
        claims.home_foundation_id = self.home_foundation_id;
        claims.can_cross_foundation = self.can_cross_foundation;
        claims.as_foundation_id = self.as_foundation_id;
        claims.as_role_id = self.as_role_id;
        claims.as_role = self.as_role.clone();
    }
}

#[derive(Clone)]
pub struct AuthService {
    repository: AuthRepository,
}

impl AuthService {
    pub fn new(repository: AuthRepository) -> Self {
        Self { repository }
    }

    pub async fn register(&self, body: RegisterRequest) -> Result<UserResponse, AppError> {
        let existing_user = self.repository.find_by_email(&body.email).await?;

        if existing_user.is_some() {
            return Err(AppError::BadRequest("Email already exists".into()));
        }

        let user = self
            .repository
            .create_user(body.name, body.email, body.password)
            .await?;

        Ok(UserResponse::from_entity(&user))
    }

    pub async fn login(&self, body: LoginRequest) -> Result<AuthResponse, AppError> {
        // 1. Fetch user dengan roles (1x query)
        let (user, roles) = self
            .repository
            .find_by_email_with_roles(&body.email)
            .await?
            .ok_or(AppError::Unauthorized("Invalid credentials".into()))?;

        // 2. Verify password
        if !password::verify(&body.password, &user.password)? {
            return Err(AppError::Unauthorized("Invalid credentials".into()));
        }

        // 3. Resolve permissions
        let permissions = PermissionService::resolve_user_permissions(
            self.repository.conn(),
            user.id,
            user.foundation_id,
        )
        .await?
        .into_iter()
        .collect::<Vec<_>>();

        let array_roles: Vec<String> = roles.iter().map(|r| r.code.clone()).collect();
        let session = Session::home(user.foundation_id, &array_roles);

        // 4. Buat tokens
        let (access_token, refresh_token) =
            self.generate_token_pair(user.id, &session, &array_roles, &permissions)?;

        Ok(AuthResponse {
            user: UserResponse::from_user_with_roles(&user, &roles),
            access_token,
            refresh_token,
            token_type: "Bearer".into(),
            expires_in: self.get_token_expiration(),
            foundation_id: session.foundation_id,
            foundation_name: self.foundation_name(session.foundation_id).await,
            home_foundation_id: session.home_foundation_id,
            can_cross_foundation: session.can_cross_foundation,
            as_foundation_id: session.as_foundation_id,
            as_role: session.as_role.clone(),
            as_role_id: session.as_role_id,
        })
    }

    /// Login-as: system_owner / user yayasan 1 berpindah konteks ke
    /// yayasan lain (atau semua yayasan), opsional dibatasi satu role
    /// di yayasan tujuan. Token baru membawa yayasan efektifnya,
    /// sehingga seluruh CRUD/list otomatis ter-scope yayasan tersebut
    /// tanpa frontend mengirim foundation_id.
    pub async fn login_as(
        &self,
        claims: &jwt::Claims,
        body: LoginAsRequest,
    ) -> Result<AuthResponse, AppError> {
        if !claims.can_cross_foundation {
            return Err(AppError::Forbidden(
                "Hanya system_owner / user yayasan 1 yang boleh lintas yayasan".into(),
            ));
        }

        let (user, roles) = self
            .repository
            .find_by_id_with_roles(claims.user_id)
            .await?
            .ok_or(AppError::Unauthorized("User not found".into()))?;

        let home = if claims.home_foundation_id != 0 {
            claims.home_foundation_id
        } else {
            user.foundation_id
        };

        // Role tujuan (bila dipilih) menentukan yayasan tujuannya.
        let target_role = match body.role_id {
            Some(role_id) => {
                let role = entity::roles::Entity::find_by_id(role_id)
                    .one(self.repository.conn())
                    .await?
                    .ok_or_else(|| AppError::BadRequest("Role tidak ditemukan".into()))?;
                Some(role)
            }
            None => None,
        };

        let effective = match (body.foundation_id, &target_role) {
            (Some(fid), _) => fid,
            (None, Some(role)) => role.foundation_id,
            (None, None) => home,
        };

        if effective < 0 {
            return Err(AppError::BadRequest("foundation_id tidak valid".into()));
        }
        if effective > 0 {
            let exists = entity::foundations::Entity::find_by_id(effective)
                .one(self.repository.conn())
                .await?
                .is_some();
            if !exists {
                return Err(AppError::BadRequest("Yayasan tidak ditemukan".into()));
            }
        }
        if let Some(role) = &target_role {
            if effective == 0 {
                return Err(AppError::BadRequest(
                    "Login-as role harus memilih satu yayasan".into(),
                ));
            }
            if role.foundation_id != effective {
                return Err(AppError::BadRequest(
                    "Role tersebut bukan milik yayasan tujuan".into(),
                ));
            }
        }

        let (array_roles, permissions) = if let Some(role) = &target_role {
            // Akses dibatasi persis role yang dipilih.
            let perms = PermissionService::resolve_role_permissions(
                self.repository.conn(),
                role.id,
                effective,
            )
            .await?;
            (vec![role.code.clone()], perms)
        } else {
            let array_roles: Vec<String> = roles.iter().map(|r| r.code.clone()).collect();
            // Mode semua yayasan: permission di-resolve dari yayasan asal.
            let perm_foundation = if effective == 0 { home } else { effective };
            let perms = PermissionService::resolve_user_permissions(
                self.repository.conn(),
                user.id,
                perm_foundation,
            )
            .await?
            .into_iter()
            .collect::<Vec<_>>();
            (array_roles, perms)
        };

        let session = Session {
            foundation_id: effective,
            home_foundation_id: home,
            can_cross_foundation: true,
            as_foundation_id: if effective == home && target_role.is_none() {
                None
            } else {
                Some(effective)
            },
            as_role_id: target_role.as_ref().map(|r| r.id),
            as_role: target_role.as_ref().map(|r| r.code.clone()),
        };

        let (access_token, refresh_token) =
            self.generate_token_pair(user.id, &session, &array_roles, &permissions)?;

        Ok(AuthResponse {
            user: UserResponse::from_user_with_roles(&user, &roles),
            access_token,
            refresh_token,
            token_type: "Bearer".into(),
            expires_in: self.get_token_expiration(),
            foundation_id: session.foundation_id,
            foundation_name: self.foundation_name(session.foundation_id).await,
            home_foundation_id: session.home_foundation_id,
            can_cross_foundation: session.can_cross_foundation,
            as_foundation_id: session.as_foundation_id,
            as_role: session.as_role.clone(),
            as_role_id: session.as_role_id,
        })
    }

    pub async fn refresh_token(&self, token: String) -> Result<RefreshTokenResponse, AppError> {
        // 1. Verify refresh token
        let claims = jwt::verify_refresh_token(&token)
            .map_err(|_| AppError::Unauthorized("Invalid or expired refresh token".into()))?;

        // 2. Pastikan ini memang refresh token
        if claims.token_type != "refresh" {
            return Err(AppError::Unauthorized("Invalid token type".into()));
        }

        // 3. Cek user masih ada di DB
        let (user, roles) = self
            .repository
            .find_by_id_with_roles(claims.user_id)
            .await?
            .ok_or(AppError::Unauthorized("User not found".into()))?;

        // 4. Sesi dipertahankan dari refresh token (termasuk login-as),
        //    permission di-resolve ulang sesuai sesi tersebut.
        let session = Session::from_claims(&claims);
        let (array_roles, permissions) = if let Some(role_id) = session.as_role_id {
            let perms = PermissionService::resolve_role_permissions(
                self.repository.conn(),
                role_id,
                session.foundation_id,
            )
            .await?;
            (claims.roles.clone(), perms)
        } else {
            let array_roles: Vec<String> = roles.iter().map(|r| r.code.clone()).collect();
            let perm_foundation = if session.foundation_id == 0 {
                session.home_foundation_id
            } else {
                session.foundation_id
            };
            let perms = PermissionService::resolve_user_permissions(
                self.repository.conn(),
                user.id,
                perm_foundation,
            )
            .await?
            .into_iter()
            .collect::<Vec<_>>();
            (array_roles, perms)
        };

        let mut access_claims = jwt::Claims::new(
            user.id,
            session.foundation_id,
            "access".into(),
            array_roles.clone(),
            permissions.clone(),
        );
        session.apply(&mut access_claims);
        let mut new_refresh_claims = jwt::Claims::new(
            claims.user_id,
            session.foundation_id,
            "refresh".into(),
            array_roles,
            permissions,
        );
        session.apply(&mut new_refresh_claims);

        let access_token = jwt::create_token(&access_claims)?;
        let refresh_token = jwt::create_refresh_token(&new_refresh_claims)?;
        Ok(RefreshTokenResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".into(),
            expires_in: self.get_token_expiration(),
        })
    }

    async fn foundation_name(&self, foundation_id: i64) -> String {
        if foundation_id == 0 {
            return "Semua Yayasan".into();
        }
        entity::foundations::Entity::find_by_id(foundation_id)
            .filter(entity::foundations::Column::DeletedAt.is_null())
            .one(self.repository.conn())
            .await
            .ok()
            .flatten()
            .map(|f| f.name)
            .unwrap_or_else(|| format!("Yayasan #{foundation_id}"))
    }

    // ← Helper agar tidak duplikasi logic token generation
    fn generate_token_pair(
        &self,
        user_id: i64,
        session: &Session,
        roles: &[String],
        permissions: &[String],
    ) -> Result<(String, String), AppError> {
        let mut access_claims = jwt::Claims::new(
            user_id,
            session.foundation_id,
            "access".into(),
            roles.to_vec(),
            permissions.to_vec(),
        );
        session.apply(&mut access_claims);
        let mut refresh_claims = jwt::Claims::new(
            user_id,
            session.foundation_id,
            "refresh".into(),
            roles.to_vec(),
            permissions.to_vec(),
        );
        session.apply(&mut refresh_claims);

        let access_token = jwt::create_token(&access_claims)?;
        let refresh_token = jwt::create_refresh_token(&refresh_claims)?;

        Ok((access_token, refresh_token))
    }

    fn get_token_expiration(&self) -> i64 {
        env::var("JWT_EXPIRATION")
            .unwrap_or("900".to_string())
            .parse()
            .unwrap_or(900)
    }
}
