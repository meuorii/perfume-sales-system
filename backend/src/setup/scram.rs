//! PostgreSQL SCRAM-SHA-256 verifier for generated ASCII passwords only.
use base64::{Engine, engine::general_purpose::STANDARD};
use hmac::{Hmac, Mac};
use pbkdf2::pbkdf2_hmac;
use rand::{RngCore, rngs::OsRng};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

pub fn random_secret() -> Zeroizing<String> {
    let mut bytes = Zeroizing::new([0u8; 32]);
    OsRng.fill_bytes(bytes.as_mut());
    Zeroizing::new(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes.as_ref()))
}
fn keyed(key: &[u8], data: &[u8]) -> Result<[u8; 32], &'static str> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).map_err(|_| "Cannot derive SCRAM keys")?;
    mac.update(data);
    Ok(mac.finalize().into_bytes().into())
}
fn verifier(password: &str, salt: &[u8]) -> Result<Zeroizing<String>, &'static str> {
    if !password.is_ascii() || password.is_empty() {
        return Err("Runtime password must be nonempty ASCII");
    }
    let mut salted = Zeroizing::new([0u8; 32]);
    pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, 4096, salted.as_mut());
    let client = Zeroizing::new(keyed(salted.as_ref(), b"Client Key")?);
    let stored = Sha256::digest(client.as_ref());
    let server = Zeroizing::new(keyed(salted.as_ref(), b"Server Key")?);
    Ok(Zeroizing::new(format!(
        "SCRAM-SHA-256$4096:{}\u{24}{}:{}",
        STANDARD.encode(salt),
        STANDARD.encode(stored),
        STANDARD.encode(server.as_ref())
    )))
}
pub fn new_verifier(password: &str) -> Result<Zeroizing<String>, &'static str> {
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    verifier(password, &salt)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn postgres_format_and_random_secrets() {
        let v = verifier("pencil", b"test salt 123456").unwrap();
        // Independently calculated with Python hashlib.pbkdf2_hmac and hmac.
        assert!(
            v.as_str()
                == "SCRAM-SHA-256$4096:dGVzdCBzYWx0IDEyMzQ1Ng==$RdmEUshnG0XYJPnMxGT9XONUkciVmodL+SQr7Ba9vww=:EyGfDeqcey/QsFP1ocFEb1j34xeVHXoWKTiHi4vlejE="
        );
        let parts: Vec<_> = v.split('$').collect();
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0], "SCRAM-SHA-256");
        assert!(parts[1].starts_with("4096:"));
        for key in parts[2].split(':') {
            assert_eq!(STANDARD.decode(key).unwrap().len(), 32);
        }
        assert!(*random_secret() != *random_secret());
        assert!(verifier("pässword", b"salt").is_err());
    }
}
