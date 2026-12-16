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
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set,
};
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

/// Konteks request untuk audit & sesi (IP + user agent).
#[derive(Clone, Default)]
pub struct RequestMeta {
    pub ip: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Clone)]
pub struct AuthService {
    repository: AuthRepository,
}

impl AuthService {
    pub fn new(repository: AuthRepository) -> Self {
        Self { repository }
    }

    pub async fn register(
        &self,
        body: RegisterRequest,
        meta: &RequestMeta,
    ) -> Result<UserResponse, AppError> {
        password::validate_policy(&body.password).map_err(AppError::BadRequest)?;
        let existing_user = self.repository.find_by_email(&body.email).await?;

        if existing_user.is_some() {
            return Err(AppError::BadRequest("Email already exists".into()));
        }

        let user = self
            .repository
            .create_user(body.name, body.email, body.password)
            .await?;

        // User baru wajib verifikasi email sebelum login. User lama
        // tidak ditandai, jadi tidak terkunci oleh fitur ini.
        let mut active: entity::users::ActiveModel = user.clone().into();
        active.is_verified = Set(Some(0));
        active.email_verification_required = Set(Some(1));
        active.updated_at = Set(chrono::Utc::now());
        let _ = active.update(self.repository.conn()).await;

        self.send_auth_token_email(&user, "verify_email").await;
        self.audit(
            Some(user.id),
            Some(user.foundation_id),
            "register",
            None,
            meta,
        )
        .await;

        Ok(UserResponse::from_entity(&user))
    }

    /// Verifikasi email dari token sekali pakai.
    pub async fn verify_email(&self, token: &str, meta: &RequestMeta) -> Result<(), AppError> {
        let row = self.consume_auth_token(token, "verify_email").await?;
        if let Some(user) = entity::users::Entity::find_by_id(row.user_id)
            .one(self.repository.conn())
            .await?
        {
            let mut active: entity::users::ActiveModel = user.clone().into();
            active.is_verified = Set(Some(1));
            active.email_verification_required = Set(Some(0));
            active.updated_at = Set(chrono::Utc::now());
            active.update(self.repository.conn()).await?;
            self.audit(
                Some(user.id),
                Some(user.foundation_id),
                "email_verified",
                None,
                meta,
            )
            .await;
        }
        Ok(())
    }

    /// Kirim ulang verifikasi. Respons selalu generik agar tidak
    /// membocorkan email mana yang terdaftar.
    pub async fn resend_verification(&self, email: &str) {
        if let Ok(Some(user)) = self.repository.find_by_email(email).await {
            if user.is_verified != Some(1) {
                self.send_auth_token_email(&user, "verify_email").await;
            }
        }
    }

    /// Minta reset password. Respons selalu generik.
    pub async fn forgot_password(&self, email: &str, meta: &RequestMeta) {
        if let Ok(Some(user)) = self.repository.find_by_email(email).await {
            self.send_auth_token_email(&user, "reset_password").await;
            self.audit(
                Some(user.id),
                Some(user.foundation_id),
                "password_reset_requested",
                None,
                meta,
            )
            .await;
        }
    }

    /// Reset password: hash Argon2id baru, semua sesi dicabut,
    /// token_version naik sehingga access token lama ditolak.
    pub async fn reset_password(
        &self,
        token: &str,
        new_password: &str,
        meta: &RequestMeta,
    ) -> Result<(), AppError> {
        password::validate_policy(new_password).map_err(AppError::BadRequest)?;
        let row = self.consume_auth_token(token, "reset_password").await?;
        let user = entity::users::Entity::find_by_id(row.user_id)
            .one(self.repository.conn())
            .await?
            .ok_or_else(|| AppError::not_found("User tidak ditemukan"))?;
        let now = chrono::Utc::now();
        let mut active: entity::users::ActiveModel = user.clone().into();
        active.password =
            Set(password::hash(new_password).map_err(AppError::InternalServerError)?);
        active.token_version = Set(Some(user.token_version.unwrap_or(0) + 1));
        active.failed_login_attempts = Set(Some(0));
        active.locked_until = Set(None);
        active.updated_at = Set(now);
        active.update(self.repository.conn()).await?;
        crate::cache::invalidate_token_version(user.id);

        let sessions = entity::auth_sessions::Entity::find()
            .filter(entity::auth_sessions::Column::UserId.eq(user.id))
            .filter(entity::auth_sessions::Column::RevokedAt.is_null())
            .all(self.repository.conn())
            .await?;
        for session in sessions {
            let mut a: entity::auth_sessions::ActiveModel = session.into();
            a.revoked_at = Set(Some(now));
            a.updated_at = Set(now);
            let _ = a.update(self.repository.conn()).await;
        }
        self.audit(
            Some(user.id),
            Some(user.foundation_id),
            "password_reset",
            None,
            meta,
        )
        .await;
        Ok(())
    }

    async fn consume_auth_token(
        &self,
        token: &str,
        purpose: &str,
    ) -> Result<entity::auth_tokens::Model, AppError> {
        let row = entity::auth_tokens::Entity::find()
            .filter(entity::auth_tokens::Column::TokenHash.eq(jwt::hash_token(token)))
            .filter(entity::auth_tokens::Column::Purpose.eq(purpose))
            .one(self.repository.conn())
            .await?
            .ok_or_else(|| AppError::BadRequest("Token tidak valid".into()))?;
        if row.used_at.is_some() || row.expires_at < chrono::Utc::now() {
            return Err(AppError::BadRequest(
                "Token sudah dipakai atau kedaluwarsa, minta yang baru".into(),
            ));
        }
        let now = chrono::Utc::now();
        let mut active: entity::auth_tokens::ActiveModel = row.clone().into();
        active.used_at = Set(Some(now));
        active.updated_at = Set(now);
        active.update(self.repository.conn()).await?;
        Ok(row)
    }

    /// Buat token sekali pakai (token lama sejenis dibatalkan) lalu
    /// kirim emailnya lewat Mandrill, memakai template per yayasan
    /// bila ada, menghormati notification_type_settings yayasan user.
    /// Tanpa konfigurasi Mandrill, token tetap dibuat dan kegagalan
    /// tercatat di notification_logs.
    async fn send_auth_token_email(&self, user: &entity::users::Model, purpose: &str) {
        let now = chrono::Utc::now();
        if let Ok(old) = entity::auth_tokens::Entity::find()
            .filter(entity::auth_tokens::Column::UserId.eq(user.id))
            .filter(entity::auth_tokens::Column::Purpose.eq(purpose))
            .filter(entity::auth_tokens::Column::UsedAt.is_null())
            .all(self.repository.conn())
            .await
        {
            for row in old {
                let mut a: entity::auth_tokens::ActiveModel = row.into();
                a.used_at = Set(Some(now));
                a.updated_at = Set(now);
                let _ = a.update(self.repository.conn()).await;
            }
        }
        let token = format!(
            "{}{}",
            uuid::Uuid::new_v4().simple(),
            uuid::Uuid::new_v4().simple()
        );
        let hours: i64 = if purpose == "verify_email" { 24 } else { 1 };
        let row = entity::auth_tokens::ActiveModel {
            user_id: Set(user.id),
            purpose: Set(purpose.to_string()),
            token_hash: Set(jwt::hash_token(&token)),
            expires_at: Set(now + chrono::Duration::hours(hours)),
            used_at: Set(None),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        };
        if row.insert(self.repository.conn()).await.is_err() {
            return;
        }

        let app_url = env::var("APP_URL").unwrap_or_else(|_| "http://localhost:3000".into());
        let (path, template_type, subject_default, body_default) = if purpose == "verify_email" {
            (
                "verify-email",
                "verifikasi_registrasi",
                "Verifikasi email Anda",
                "Halo {{nama}},\n\nKlik tautan berikut untuk memverifikasi email Anda (berlaku 24 jam):\n{{link_verifikasi}}\n",
            )
        } else {
            (
                "reset-password",
                "reset_password",
                "Reset password Anda",
                "Halo {{nama}},\n\nKlik tautan berikut untuk mengatur ulang password Anda (berlaku 1 jam):\n{{link_reset}}\n\nAbaikan email ini bila Anda tidak memintanya.\n",
            )
        };
        let link = format!("{app_url}/{path}?token={token}");

        // Template per yayasan, jatuh ke yayasan 1, lalu bawaan kode.
        let mut subject = subject_default.to_string();
        let mut body = body_default.to_string();
        for fid in [user.foundation_id, 1] {
            if let Ok(Some(tpl)) = entity::notification_templates::Entity::find()
                .filter(entity::notification_templates::Column::FoundationId.eq(fid))
                .filter(entity::notification_templates::Column::Channel.eq("email"))
                .filter(entity::notification_templates::Column::Type.eq(template_type))
                .filter(entity::notification_templates::Column::IsActive.eq(1))
                .one(self.repository.conn())
                .await
            {
                if let Some(s) = tpl.subject {
                    subject = s;
                }
                body = tpl.body;
                break;
            }
        }
        let render = |text: &str| {
            text.replace("{{nama}}", &user.name)
                .replace("{{link_verifikasi}}", &link)
                .replace("{{link_reset}}", &link)
                .replace("{{yayasan}}", &format!("Yayasan #{}", user.foundation_id))
        };
        let subject = render(&subject);
        let body = render(&body);

        // Hormati pengaturan jenis pengiriman yayasan user (keputusan
        // 2026-12-16): jenis spesifik menang atas "*". Bila dimatikan,
        // email tidak dikirim dan tercatat skipped tanpa tautan token.
        let mut disabled_reason: Option<String> = None;
        for t in [template_type, "*"] {
            if let Ok(Some(row)) = entity::notification_type_settings::Entity::find()
                .filter(entity::notification_type_settings::Column::FoundationId.eq(user.foundation_id))
                .filter(entity::notification_type_settings::Column::Channel.eq("email"))
                .filter(entity::notification_type_settings::Column::Type.eq(t))
                .one(self.repository.conn())
                .await
            {
                if row.is_active == 0 {
                    disabled_reason = Some(row.reason.unwrap_or_else(|| {
                        if t == "*" {
                            "Semua pengiriman email dinonaktifkan yayasan ini".to_string()
                        } else {
                            format!("Jenis {template_type} via email dinonaktifkan yayasan ini")
                        }
                    }));
                }
                break;
            }
        }
        let (status, provider_response, body) = match disabled_reason {
            Some(reason) => (
                "skipped".to_string(),
                Some(reason),
                format!("[{template_type}] dilewati: jenis pengiriman dinonaktifkan"),
            ),
            None => {
                let (status, provider_response) =
                    self.send_mandrill(user, &subject, &body).await;
                (status, provider_response, body)
            }
        };
        let log = entity::notification_logs::ActiveModel {
            foundation_id: Set(user.foundation_id),
            channel: Set("email".into()),
            provider: Set("mandrill".into()),
            recipient: Set(user.email.clone()),
            subject: Set(Some(subject)),
            message: Set(body),
            status: Set(status),
            provider_message_id: Set(None),
            provider_response: Set(provider_response),
            sent_by: Set(None),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        };
        let _ = log.insert(self.repository.conn()).await;
    }

    async fn send_mandrill(
        &self,
        user: &entity::users::Model,
        subject: &str,
        body: &str,
    ) -> (String, Option<String>) {
        let (Ok(key), Ok(from)) = (env::var("MANDRILL_API_KEY"), env::var("MAIL_FROM_EMAIL"))
        else {
            return (
                "failed".into(),
                Some("MANDRILL_API_KEY/MAIL_FROM_EMAIL belum diisi di api/.env".into()),
            );
        };
        let base = env::var("MANDRILL_API_BASE")
            .unwrap_or_else(|_| "https://mandrillapp.com/api/1.0".into());
        let payload = serde_json::json!({
            "key": key,
            "message": {
                "text": body,
                "html": body.replace('\n', "<br>"),
                "subject": subject,
                "from_email": from,
                "from_name": env::var("MAIL_FROM_NAME").unwrap_or_else(|_| "Sekolah".into()),
                "to": [{"email": user.email, "name": user.name, "type": "to"}]
            }
        });
        match reqwest::Client::new()
            .post(format!("{base}/messages/send.json"))
            .json(&payload)
            .send()
            .await
        {
            Ok(resp) => {
                let text = resp.text().await.unwrap_or_default();
                let sent = text.contains("\"status\":\"sent\"")
                    || text.contains("\"status\": \"sent\"")
                    || text.contains("queued");
                (
                    if sent { "sent".into() } else { "failed".into() },
                    Some(text),
                )
            }
            Err(e) => ("failed".into(), Some(e.to_string())),
        }
    }

    pub async fn login(
        &self,
        body: LoginRequest,
        meta: &RequestMeta,
    ) -> Result<AuthResponse, AppError> {
        // 1. Fetch user dengan roles (1x query)
        let found = self
            .repository
            .find_by_email_with_roles(&body.email)
            .await?;
        let (user, roles) = match found {
            Some(pair) => pair,
            None => {
                self.audit(None, None, "login_failed", Some(&body.email), meta)
                    .await;
                return Err(AppError::Unauthorized("Invalid credentials".into()));
            }
        };

        // 2. Lockout per akun setelah gagal berulang.
        if let Some(locked_until) = user.locked_until {
            if locked_until > chrono::Utc::now() {
                self.audit(
                    Some(user.id),
                    Some(user.foundation_id),
                    "login_locked",
                    Some(&body.email),
                    meta,
                )
                .await;
                return Err(AppError::Unauthorized(format!(
                    "Akun terkunci sementara sampai {} UTC karena terlalu banyak gagal login",
                    locked_until.format("%H:%M")
                )));
            }
        }

        // 3. Verify password
        if !password::verify(&body.password, &user.password).map_err(AppError::InternalServerError)? {
            let attempts = user.failed_login_attempts.unwrap_or(0) + 1;
            let max_attempts: i64 = env::var("LOGIN_MAX_ATTEMPTS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(5);
            let lock_minutes: i64 = env::var("LOGIN_LOCK_MINUTES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(15);
            let locked = attempts >= max_attempts;
            let mut active: entity::users::ActiveModel = user.clone().into();
            active.failed_login_attempts = Set(Some(if locked { 0 } else { attempts }));
            if locked {
                active.locked_until =
                    Set(Some(chrono::Utc::now() + chrono::Duration::minutes(lock_minutes)));
            }
            active.updated_at = Set(chrono::Utc::now());
            let _ = active.update(self.repository.conn()).await;
            self.audit(
                Some(user.id),
                Some(user.foundation_id),
                if locked { "account_locked" } else { "login_failed" },
                Some(&body.email),
                meta,
            )
            .await;
            return Err(AppError::Unauthorized("Invalid credentials".into()));
        }

        // 4. Verifikasi email wajib untuk user register baru.
        if user.email_verification_required == Some(1) && user.is_verified != Some(1) {
            self.audit(
                Some(user.id),
                Some(user.foundation_id),
                "login_unverified",
                Some(&body.email),
                meta,
            )
            .await;
            return Err(AppError::Forbidden(
                "Email belum terverifikasi. Periksa kotak masuk Anda atau minta kirim ulang verifikasi.".into(),
            ));
        }

        // 5. Login berhasil: reset hitungan gagal + rehash bcrypt lama
        // ke Argon2id secara transparan.
        if user.failed_login_attempts.unwrap_or(0) > 0
            || user.locked_until.is_some()
            || password::needs_rehash(&user.password)
        {
            let mut active: entity::users::ActiveModel = user.clone().into();
            active.failed_login_attempts = Set(Some(0));
            active.locked_until = Set(None);
            if password::needs_rehash(&user.password) {
                if let Ok(new_hash) = password::hash(&body.password) {
                    active.password = Set(new_hash);
                }
            }
            active.updated_at = Set(chrono::Utc::now());
            let _ = active.update(self.repository.conn()).await;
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

        // 4. Buat tokens (family sesi baru, tercatat di auth_sessions)
        let (access_token, refresh_token) = self
            .issue_token_pair(&user, &session, &array_roles, &permissions, None, meta)
            .await?;
        self.audit(
            Some(user.id),
            Some(session.foundation_id),
            "login",
            None,
            meta,
        )
        .await;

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
        meta: &RequestMeta,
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

        // Sesi lama di family yang sama dicabut (rotasi), agar refresh
        // token sebelum login-as tidak bisa dipakai lagi.
        if let Some(sid) = &claims.sid {
            self.revoke_session_row(sid, None).await;
        }
        let (access_token, refresh_token) = self
            .issue_token_pair(
                &user,
                &session,
                &array_roles,
                &permissions,
                claims.fam.clone(),
                meta,
            )
            .await?;
        self.audit(
            Some(user.id),
            Some(session.foundation_id),
            "login_as",
            Some(&format!(
                "yayasan {} role {}",
                session.foundation_id,
                session.as_role.as_deref().unwrap_or("-")
            )),
            meta,
        )
        .await;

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

    /// Refresh dengan rotasi: token lama wajib ada di auth_sessions,
    /// belum dicabut, dan token_version cocok. Token lama yang sudah
    /// dicabut/diganti dipakai lagi = indikasi pencurian, seluruh
    /// family dibatalkan (OAuth 2.0 Security BCP).
    pub async fn refresh_token(
        &self,
        token: String,
        meta: &RequestMeta,
    ) -> Result<RefreshTokenResponse, AppError> {
        let claims = jwt::verify_refresh_token(&token)
            .map_err(|_| AppError::Unauthorized("Invalid or expired refresh token".into()))?;
        if claims.token_type != "refresh" {
            return Err(AppError::Unauthorized("Invalid token type".into()));
        }

        let row = entity::auth_sessions::Entity::find()
            .filter(entity::auth_sessions::Column::TokenHash.eq(jwt::hash_token(&token)))
            .one(self.repository.conn())
            .await?;
        let row = match row {
            Some(row) => row,
            None => {
                return Err(AppError::Unauthorized(
                    "Sesi tidak dikenal, silakan login ulang".into(),
                ))
            }
        };
        if row.revoked_at.is_some() {
            // Pemakaian ulang token yang sudah dirotasi/dicabut.
            self.revoke_family(&row.family_id).await;
            self.audit(
                Some(row.user_id),
                Some(row.foundation_id),
                "refresh_reuse_detected",
                Some(&row.family_id),
                meta,
            )
            .await;
            return Err(AppError::Unauthorized(
                "Refresh token sudah tidak berlaku, silakan login ulang".into(),
            ));
        }

        let (user, roles) = self
            .repository
            .find_by_id_with_roles(claims.user_id)
            .await?
            .ok_or(AppError::Unauthorized("User not found".into()))?;
        if claims.tv != user.token_version.unwrap_or(0) {
            return Err(AppError::Unauthorized(
                "Sesi telah dicabut, silakan login ulang".into(),
            ));
        }

        // Sesi dipertahankan dari refresh token (termasuk login-as),
        // permission di-resolve ulang sesuai sesi tersebut.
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

        // Rotasi: baris lama ditandai diganti sesi baru di family sama.
        let (access_token, refresh_token, new_sid) = self
            .issue_token_pair_inner(
                &user,
                &session,
                &array_roles,
                &permissions,
                Some(row.family_id.clone()),
                meta,
            )
            .await?;
        self.revoke_session_row(&row.session_id, Some(&new_sid)).await;

        Ok(RefreshTokenResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".into(),
            expires_in: self.get_token_expiration(),
        })
    }

    /// Logout: cabut family sesi saat ini (refresh token dari cookie/
    /// body, atau klaim fam dari access token). Access token yang
    /// sudah terbit tetap berlaku maks 15 menit.
    pub async fn logout(
        &self,
        claims: Option<&jwt::Claims>,
        refresh_token: Option<&str>,
        meta: &RequestMeta,
    ) {
        let mut family = claims.and_then(|c| c.fam.clone());
        if family.is_none() {
            if let Some(token) = refresh_token {
                if let Ok(Some(row)) = entity::auth_sessions::Entity::find()
                    .filter(
                        entity::auth_sessions::Column::TokenHash.eq(jwt::hash_token(token)),
                    )
                    .one(self.repository.conn())
                    .await
                {
                    family = Some(row.family_id);
                }
            }
        }
        if let Some(family) = family {
            self.revoke_family(&family).await;
        }
        if let Some(claims) = claims {
            self.audit(
                Some(claims.user_id),
                Some(claims.foundation_id),
                "logout",
                None,
                meta,
            )
            .await;
        }
    }

    /// Logout semua perangkat: cabut semua sesi + naikkan
    /// token_version sehingga access token lama langsung ditolak
    /// middleware.
    pub async fn logout_all(&self, claims: &jwt::Claims, meta: &RequestMeta) -> Result<(), AppError> {
        let now = chrono::Utc::now();
        let rows = entity::auth_sessions::Entity::find()
            .filter(entity::auth_sessions::Column::UserId.eq(claims.user_id))
            .filter(entity::auth_sessions::Column::RevokedAt.is_null())
            .all(self.repository.conn())
            .await?;
        for row in rows {
            let mut active: entity::auth_sessions::ActiveModel = row.into();
            active.revoked_at = Set(Some(now));
            active.updated_at = Set(now);
            let _ = active.update(self.repository.conn()).await;
        }
        if let Some(user) = entity::users::Entity::find_by_id(claims.user_id)
            .one(self.repository.conn())
            .await?
        {
            let mut active: entity::users::ActiveModel = user.clone().into();
            active.token_version = Set(Some(user.token_version.unwrap_or(0) + 1));
            active.updated_at = Set(now);
            active.update(self.repository.conn()).await?;
        }
        crate::cache::invalidate_token_version(claims.user_id);
        self.audit(
            Some(claims.user_id),
            Some(claims.foundation_id),
            "logout_all",
            None,
            meta,
        )
        .await;
        Ok(())
    }

    /// Daftar sesi aktif user (per family, baris terbaru tiap family).
    pub async fn list_sessions(
        &self,
        claims: &jwt::Claims,
    ) -> Result<Vec<crate::modules::identity::auth::dto::SessionInfo>, AppError> {
        let rows = entity::auth_sessions::Entity::find()
            .filter(entity::auth_sessions::Column::UserId.eq(claims.user_id))
            .filter(entity::auth_sessions::Column::RevokedAt.is_null())
            .filter(entity::auth_sessions::Column::ExpiresAt.gt(chrono::Utc::now()))
            .order_by_desc(entity::auth_sessions::Column::CreatedAt)
            .all(self.repository.conn())
            .await?;
        Ok(rows
            .into_iter()
            .map(|r| crate::modules::identity::auth::dto::SessionInfo {
                session_id: r.session_id.clone(),
                current: claims.sid.as_deref() == Some(r.session_id.as_str()),
                ip_address: r.ip_address,
                user_agent: r.user_agent,
                created_at: r.created_at.to_rfc3339(),
                expires_at: r.expires_at.to_rfc3339(),
            })
            .collect())
    }

    /// Cabut satu sesi milik user sendiri (per session_id).
    pub async fn revoke_session(
        &self,
        claims: &jwt::Claims,
        session_id: &str,
        meta: &RequestMeta,
    ) -> Result<(), AppError> {
        let row = entity::auth_sessions::Entity::find()
            .filter(entity::auth_sessions::Column::SessionId.eq(session_id))
            .filter(entity::auth_sessions::Column::UserId.eq(claims.user_id))
            .one(self.repository.conn())
            .await?
            .ok_or_else(|| AppError::not_found("Sesi tidak ditemukan"))?;
        self.revoke_family(&row.family_id).await;
        self.audit(
            Some(claims.user_id),
            Some(claims.foundation_id),
            "session_revoked",
            Some(session_id),
            meta,
        )
        .await;
        Ok(())
    }

    async fn revoke_family(&self, family_id: &str) {
        let now = chrono::Utc::now();
        if let Ok(rows) = entity::auth_sessions::Entity::find()
            .filter(entity::auth_sessions::Column::FamilyId.eq(family_id))
            .filter(entity::auth_sessions::Column::RevokedAt.is_null())
            .all(self.repository.conn())
            .await
        {
            for row in rows {
                let mut active: entity::auth_sessions::ActiveModel = row.into();
                active.revoked_at = Set(Some(now));
                active.updated_at = Set(now);
                let _ = active.update(self.repository.conn()).await;
            }
        }
    }

    async fn revoke_session_row(&self, session_id: &str, replaced_by: Option<&str>) {
        let now = chrono::Utc::now();
        if let Ok(Some(row)) = entity::auth_sessions::Entity::find()
            .filter(entity::auth_sessions::Column::SessionId.eq(session_id))
            .one(self.repository.conn())
            .await
        {
            if row.revoked_at.is_none() {
                let mut active: entity::auth_sessions::ActiveModel = row.into();
                active.revoked_at = Set(Some(now));
                active.replaced_by = Set(replaced_by.map(|s| s.to_string()));
                active.last_used_at = Set(Some(now));
                active.updated_at = Set(now);
                let _ = active.update(self.repository.conn()).await;
            }
        }
    }

    /// Catat audit keamanan; kegagalan mencatat tidak menggagalkan
    /// request utama.
    async fn audit(
        &self,
        user_id: Option<i64>,
        foundation_id: Option<i64>,
        action: &str,
        detail: Option<&str>,
        meta: &RequestMeta,
    ) {
        let now = chrono::Utc::now();
        let row = entity::auth_audit_logs::ActiveModel {
            user_id: Set(user_id),
            foundation_id: Set(foundation_id),
            action: Set(action.to_string()),
            detail: Set(detail.map(|d| d.to_string())),
            ip_address: Set(meta.ip.clone()),
            user_agent: Set(meta.user_agent.clone()),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        };
        let _ = row.insert(self.repository.conn()).await;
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

    async fn issue_token_pair(
        &self,
        user: &entity::users::Model,
        session: &Session,
        roles: &[String],
        permissions: &[String],
        family: Option<String>,
        meta: &RequestMeta,
    ) -> Result<(String, String), AppError> {
        let (access, refresh, _) = self
            .issue_token_pair_inner(user, session, roles, permissions, family, meta)
            .await?;
        Ok((access, refresh))
    }

    /// Terbitkan pasangan token + catat refresh-nya di auth_sessions
    /// (hash saja). Mengembalikan juga session_id baru untuk rotasi.
    async fn issue_token_pair_inner(
        &self,
        user: &entity::users::Model,
        session: &Session,
        roles: &[String],
        permissions: &[String],
        family: Option<String>,
        meta: &RequestMeta,
    ) -> Result<(String, String, String), AppError> {
        let sid = uuid::Uuid::new_v4().to_string();
        let fam = family.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let tv = user.token_version.unwrap_or(0);

        let mut access_claims = jwt::Claims::new(
            user.id,
            session.foundation_id,
            "access".into(),
            roles.to_vec(),
            permissions.to_vec(),
        );
        session.apply(&mut access_claims);
        access_claims.sid = Some(sid.clone());
        access_claims.fam = Some(fam.clone());
        access_claims.tv = tv;

        let mut refresh_claims = jwt::Claims::new(
            user.id,
            session.foundation_id,
            "refresh".into(),
            roles.to_vec(),
            permissions.to_vec(),
        );
        session.apply(&mut refresh_claims);
        refresh_claims.sid = Some(sid.clone());
        refresh_claims.fam = Some(fam.clone());
        refresh_claims.tv = tv;

        let access_token = jwt::create_token(&access_claims)
            .map_err(|e| AppError::InternalServerError(e.to_string()))?;
        let refresh_token = jwt::create_refresh_token(&refresh_claims)
            .map_err(|e| AppError::InternalServerError(e.to_string()))?;

        let now = chrono::Utc::now();
        let row = entity::auth_sessions::ActiveModel {
            session_id: Set(sid.clone()),
            family_id: Set(fam),
            user_id: Set(user.id),
            foundation_id: Set(session.foundation_id),
            token_hash: Set(jwt::hash_token(&refresh_token)),
            token_version: Set(tv),
            ip_address: Set(meta.ip.clone()),
            user_agent: Set(meta.user_agent.clone()),
            expires_at: Set(
                now + chrono::Duration::seconds(jwt::refresh_expiration_secs()),
            ),
            revoked_at: Set(None),
            replaced_by: Set(None),
            last_used_at: Set(None),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        };
        row.insert(self.repository.conn()).await?;

        Ok((access_token, refresh_token, sid))
    }

    fn get_token_expiration(&self) -> i64 {
        env::var("JWT_EXPIRATION")
            .unwrap_or("900".to_string())
            .parse()
            .unwrap_or(900)
    }
}
