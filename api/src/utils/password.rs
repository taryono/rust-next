//! Hash password Argon2id (standar OWASP) dengan verifikasi
//! mundur ke bcrypt lama: hash bcrypt yang berhasil login
//! di-rehash ke Argon2id secara transparan.

use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use rand_core::OsRng;

pub fn hash(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| e.to_string())
}

pub fn verify(password: &str, stored: &str) -> Result<bool, String> {
    if stored.starts_with("$argon2") {
        let parsed = PasswordHash::new(stored).map_err(|e| e.to_string())?;
        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    } else {
        // Hash lama bcrypt ($2a/$2b/$2y).
        bcrypt::verify(password, stored).map_err(|e| e.to_string())
    }
}

/// Hash bukan Argon2id -> rehash setelah login berhasil.
pub fn needs_rehash(stored: &str) -> bool {
    !stored.starts_with("$argon2id$")
}

/// Kebijakan password: minimal 10 karakter, mengandung huruf dan
/// angka, maksimal 128 (hindari DoS hashing input raksasa).
pub fn validate_policy(password: &str) -> Result<(), String> {
    if password.chars().count() < 10 {
        return Err("Password minimal 10 karakter".into());
    }
    if password.chars().count() > 128 {
        return Err("Password maksimal 128 karakter".into());
    }
    if !password.chars().any(|c| c.is_alphabetic()) {
        return Err("Password harus mengandung huruf".into());
    }
    if !password.chars().any(|c| c.is_ascii_digit()) {
        return Err("Password harus mengandung angka".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argon2id_roundtrip() {
        let h = hash("rahasia12345").unwrap();
        assert!(h.starts_with("$argon2id$"));
        assert!(verify("rahasia12345", &h).unwrap());
        assert!(!verify("salah12345", &h).unwrap());
        assert!(!needs_rehash(&h));
    }

    #[test]
    fn bcrypt_lama_masih_terverifikasi() {
        let h = bcrypt::hash("rahasia123", bcrypt::DEFAULT_COST).unwrap();
        assert!(verify("rahasia123", &h).unwrap());
        assert!(needs_rehash(&h));
    }

    #[test]
    fn kebijakan_password() {
        assert!(validate_policy("pendek1").is_err());
        assert!(validate_policy("hanyahurufsaja").is_err());
        assert!(validate_policy("12345678901").is_err());
        assert!(validate_policy("rahasia12345").is_ok());
    }
}
