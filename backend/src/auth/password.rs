use crate::error::SecurityError;
use argon2::{
    Algorithm, Argon2, Params, Version,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
};
use rand::rngs::OsRng;

pub fn valid_new_password(password: &str) -> bool {
    (15..=128).contains(&password.chars().count()) && password.len() <= 1024
}
pub fn valid_login_password(password: &str) -> bool {
    !password.is_empty() && password.len() <= 1024
}
pub fn hash(password: &str) -> Result<String, SecurityError> {
    let params = Params::new(19 * 1024, 2, 1, None).map_err(|_| SecurityError)?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let salt = SaltString::generate(&mut OsRng);
    argon
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|_| SecurityError)
}
pub fn verify(password: &str, encoded: &str) -> bool {
    let Ok(hash) = PasswordHash::new(encoded) else {
        return false;
    };
    if hash.algorithm.as_str() != "argon2id" {
        return false;
    }
    // Bound parameters even if a stored hash is malformed or unexpectedly expensive.
    let Ok(params) = Params::try_from(&hash) else {
        return false;
    };
    if params.m_cost() > 262144 || params.t_cost() > 10 || params.p_cost() > 4 {
        return false;
    }
    Argon2::default()
        .verify_password(password.as_bytes(), &hash)
        .is_ok()
}
pub fn normalize_email(raw: &str) -> Option<String> {
    let email = raw.trim().to_ascii_lowercase();
    if email.len() > 254 || !email.is_ascii() || email.chars().any(char::is_whitespace) {
        return None;
    }
    let (local, domain) = email.split_once('@')?;
    if local.is_empty()
        || local.len() > 64
        || domain.contains('@')
        || !domain.contains('.')
        || local.starts_with('.')
        || local.ends_with('.')
        || local.contains("..")
        || !local
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._%+-".contains(&c))
        || !domain.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
        || !domain
            .rsplit('.')
            .next()
            .is_some_and(|tld| tld.len() >= 2 && tld.bytes().all(|c| c.is_ascii_alphabetic()))
    {
        return None;
    }
    Some(email)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn email_and_policy() {
        assert_eq!(
            normalize_email(" Owner@Example.COM ").as_deref(),
            Some("owner@example.com")
        );
        assert!(normalize_email("bad@@example.com").is_none());
        assert!(valid_new_password("a long passphrase 🔑"));
        assert!(!valid_new_password("short"));
        assert!(valid_login_password("short"));
        assert!(!valid_new_password(&"x".repeat(129)));
    }
    #[test]
    fn hashes_verify_and_salts_differ() {
        let a = hash("a sufficiently long passphrase").unwrap();
        let b = hash("a sufficiently long passphrase").unwrap();
        assert_ne!(a, b);
        assert!(verify("a sufficiently long passphrase", &a));
        assert!(!verify("incorrect", &a));
        assert!(!verify("anything", "invalid"));
    }
}
