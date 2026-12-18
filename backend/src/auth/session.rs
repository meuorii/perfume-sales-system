use crate::error::SecurityError;
use axum::http::{HeaderMap, header::COOKIE};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use hmac::{Hmac, Mac};
use rand::{RngCore, rngs::OsRng};
use sha2::{Digest, Sha256};
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

pub fn new_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}
pub fn token_hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}
pub fn cookie_token(headers: &HeaderMap) -> Option<String> {
    let mut found = None;
    for header in headers.get_all(COOKIE) {
        for part in header.to_str().ok()?.split(';') {
            let cookie = cookie::Cookie::parse(part.trim().to_owned()).ok()?;
            if cookie.name() == crate::config::COOKIE_NAME {
                if found.is_some() {
                    return None;
                }
                let token = cookie.value();
                if token.len() != 43 || URL_SAFE_NO_PAD.decode(token).ok()?.len() != 32 {
                    return None;
                }
                found = Some(token.to_owned());
            }
        }
    }
    found
}
fn csrf_mac(secret: &[u8], session_id: Uuid) -> Result<HmacSha256, SecurityError> {
    let mut mac = HmacSha256::new_from_slice(secret).map_err(|_| SecurityError)?;
    mac.update(b"hsi.csrf.v1:");
    mac.update(session_id.as_bytes());
    Ok(mac)
}
pub fn csrf_token(secret: &[u8], session_id: Uuid) -> Result<String, SecurityError> {
    Ok(URL_SAFE_NO_PAD.encode(csrf_mac(secret, session_id)?.finalize().into_bytes()))
}
pub fn verify_csrf(secret: &[u8], session_id: Uuid, token: &str) -> bool {
    let Ok(bytes) = URL_SAFE_NO_PAD.decode(token) else {
        return false;
    };
    let Ok(mac) = csrf_mac(secret, session_id) else {
        return false;
    };
    mac.verify_slice(&bytes).is_ok()
}
pub fn cookie_header(
    token: &str,
    secure: bool,
    ttl_seconds: i64,
) -> Result<axum::http::HeaderValue, SecurityError> {
    let cookie = cookie::Cookie::build((crate::config::COOKIE_NAME, token.to_owned()))
        .http_only(true)
        .secure(secure)
        .same_site(cookie::SameSite::Lax)
        .path("/")
        .max_age(cookie::time::Duration::seconds(ttl_seconds))
        .build();
    cookie.to_string().parse().map_err(|_| SecurityError)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tokens_are_random_and_bound() {
        let a = new_token();
        let b = new_token();
        assert_ne!(a, b);
        assert_eq!(token_hash(&a).len(), 32);
        let id = Uuid::new_v4();
        let secret = [7; 32];
        let token = csrf_token(&secret, id).unwrap();
        assert!(verify_csrf(&secret, id, &token));
        assert!(!verify_csrf(&secret, Uuid::new_v4(), &token));
        assert!(!verify_csrf(&[8; 32], id, &token));
        assert!(!verify_csrf(&secret, id, "bad"));
    }
    #[test]
    fn cookie_attributes() {
        let header = cookie_header("token", true, 60).unwrap();
        let text = header.to_str().unwrap();
        assert!(
            text.contains("HttpOnly")
                && text.contains("Secure")
                && text.contains("SameSite=Lax")
                && text.contains("Path=/")
        );
    }
}
