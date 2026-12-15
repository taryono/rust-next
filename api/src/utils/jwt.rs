// api/src/utils/jwt.rs
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::env;

/// Role super admin: akses penuh tanpa cek permission, termasuk
/// saat login-as memakai role ini. Login-as role biasa tetap
/// dibatasi persis role tersebut (itu tujuan simulasi login-as).
pub fn is_super_role(code: &str) -> bool {
    matches!(code, "system_owner" | "super_admin" | "superadmin")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub user_id: i64,       // ✅ Tambahkan user_id sebagai i64
    pub foundation_id: i64, // ✅ Tambahkan foundation_id
    pub exp: usize,
    pub iat: usize,
    pub token_type: String,
    pub roles: Vec<String>,
    /// Permission terkompaksi agar token tidak membengkak (katalog
    /// 160 permission sebagai kode penuh membuat cookie token
    /// melewati batas 4KB dan login gagal tersimpan).
    /// Format: "users:vcud;roles:v;!kode.custom" (v=view c=create
    /// u=update d=delete; awalan ! = kode di luar katalog CRUD).
    pub permissions: String,
    /// Boleh lintas yayasan (role system_owner atau yayasan asal = 1).
    #[serde(default)]
    pub can_cross_foundation: bool,
    /// Yayasan asal user; foundation_id di atas adalah yayasan efektif
    /// (0 = semua yayasan, hanya untuk yang boleh lintas yayasan).
    #[serde(default)]
    pub home_foundation_id: i64,
    /// Yayasan tujuan saat login-as; None = sedang di yayasan asal.
    #[serde(default)]
    pub as_foundation_id: Option<i64>,
    /// Role yang sedang dipakai saat login-as (membatasi akses).
    #[serde(default)]
    pub as_role_id: Option<i64>,
    #[serde(default)]
    pub as_role: Option<String>,
    /// ID sesi refresh (auth_sessions.session_id).
    #[serde(default)]
    pub sid: Option<String>,
    /// Keluarga refresh token: satu login = satu family.
    #[serde(default)]
    pub fam: Option<String>,
    /// Versi token user; naik saat semua sesi dicabut.
    #[serde(default)]
    pub tv: i64,
}

impl Claims {
    pub fn new(
        user_id: i64,
        foundation_id: i64,
        token_type: String,
        roles: Vec<String>,
        permissions: Vec<String>,
    ) -> Self {
        let expiration = if token_type == "refresh" {
            env::var("JWT_REFRESH_EXPIRATION")
                .unwrap_or_else(|_| "604800".to_string())
                .parse::<i64>()
                .unwrap_or(604800)
        } else {
            env::var("JWT_EXPIRATION")
                .unwrap_or_else(|_| "900".to_string())
                .parse::<i64>()
                .unwrap_or(900)
        };

        let iat = Utc::now();
        let exp = iat + Duration::seconds(expiration);

        Self {
            sub: user_id.to_string(),
            user_id,       // ✅ Simpan sebagai i64
            foundation_id, // ✅ Simpan foundation_id
            iat: iat.timestamp() as usize,
            exp: exp.timestamp() as usize,
            token_type,
            roles,
            permissions: encode_permissions(&permissions),
            can_cross_foundation: false,
            home_foundation_id: foundation_id,
            as_foundation_id: None,
            as_role_id: None,
            as_role: None,
            sid: None,
            fam: None,
            tv: 0,
        }
    }

    /// Salin klaim sesi (lintas yayasan / login-as) dari klaim lain,
    /// dipakai saat refresh agar sesi login-as tidak hilang.
    pub fn with_session_from(mut self, other: &Claims) -> Self {
        self.can_cross_foundation = other.can_cross_foundation;
        self.home_foundation_id = other.home_foundation_id;
        self.as_foundation_id = other.as_foundation_id;
        self.as_role_id = other.as_role_id;
        self.as_role = other.as_role.clone();
        self.sid = other.sid.clone();
        self.fam = other.fam.clone();
        self.tv = other.tv;
        self
    }
}

// ✅ FIX: Ganti &claims jadi &Claims (huruf besar)
pub fn create_token(claims: &Claims) -> Result<String, jsonwebtoken::errors::Error> {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");

    encode(
        &Header::default(),
        claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
}

pub fn create_refresh_token(claims: &Claims) -> Result<String, jsonwebtoken::errors::Error> {
    let secret = env::var("JWT_REFRESH_SECRET")
        .unwrap_or_else(|_| env::var("JWT_SECRET").expect("JWT_SECRET must be set"));

    encode(
        &Header::default(),
        claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
}

pub fn verify_token(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;

    Ok(token_data.claims)
}

pub fn verify_refresh_token(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let secret = env::var("JWT_REFRESH_SECRET")
        .unwrap_or_else(|_| env::var("JWT_SECRET").expect("JWT_SECRET must be set"));

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )?;

    if token_data.claims.token_type != "refresh" {
        return Err(jsonwebtoken::errors::Error::from(
            jsonwebtoken::errors::ErrorKind::InvalidToken,
        ));
    }

    Ok(token_data.claims)
}

fn encode_permissions(codes: &[String]) -> String {
    use std::collections::BTreeMap;
    let mut by_resource: BTreeMap<&str, String> = BTreeMap::new();
    let mut custom: Vec<String> = Vec::new();
    for code in codes {
        match code.rsplit_once('.') {
            Some((resource, action)) => {
                let letter = match action {
                    "view" => 'v',
                    "create" => 'c',
                    "update" => 'u',
                    "delete" => 'd',
                    _ => {
                        custom.push(format!("!{code}"));
                        continue;
                    }
                };
                let entry = by_resource.entry(resource).or_default();
                if !entry.contains(letter) {
                    entry.push(letter);
                }
            }
            None => custom.push(format!("!{code}")),
        }
    }
    let mut parts: Vec<String> = by_resource
        .into_iter()
        .map(|(resource, letters)| format!("{resource}:{letters}"))
        .collect();
    parts.extend(custom);
    parts.join(";")
}

impl Claims {
    /// Daftar kode permission hasil decode klaim terkompaksi.
    pub fn permission_codes(&self) -> Vec<String> {
        let mut codes = Vec::new();
        for part in self.permissions.split(';').filter(|p| !p.is_empty()) {
            if let Some(custom) = part.strip_prefix('!') {
                codes.push(custom.to_string());
            } else if let Some((resource, letters)) = part.split_once(':') {
                for letter in letters.chars() {
                    let action = match letter {
                        'v' => "view",
                        'c' => "create",
                        'u' => "update",
                        'd' => "delete",
                        _ => continue,
                    };
                    codes.push(format!("{resource}.{action}"));
                }
            }
        }
        codes
    }

    pub fn has_permission(&self, code: &str) -> bool {
        self.permission_codes().iter().any(|c| c == code)
    }

    /// Role efektif sesi ini super admin (role asli, atau role
    /// login-as bila sedang login-as).
    pub fn is_super_admin(&self) -> bool {
        match &self.as_role {
            Some(role) => is_super_role(role),
            None => self.roles.iter().any(|r| is_super_role(r)),
        }
    }
}

/// Umur refresh token dalam detik (env JWT_REFRESH_EXPIRATION).
pub fn refresh_expiration_secs() -> i64 {
    env::var("JWT_REFRESH_EXPIRATION")
        .unwrap_or_else(|_| "604800".to_string())
        .parse::<i64>()
        .unwrap_or(604800)
}

/// SHA-256 hex token untuk disimpan di auth_sessions;
/// token aslinya tidak pernah disimpan di database.
pub fn hash_token(token: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(token.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_token_stabil_dan_berbeda() {
        assert_eq!(hash_token("abc"), hash_token("abc"));
        assert_ne!(hash_token("abc"), hash_token("abd"));
        assert_eq!(hash_token("abc").len(), 64);
    }
}
