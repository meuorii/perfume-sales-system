use base64::{Engine, engine::general_purpose::STANDARD};
use sqlx::ConnectOptions;
use sqlx::postgres::{PgConnectOptions, PgSslMode};
use std::{
    env,
    net::{IpAddr, SocketAddr},
    str::FromStr,
    time::Duration,
};
use url::Url;
use zeroize::Zeroizing;

pub const COOKIE_NAME: &str = "hsi_session";

pub struct Config {
    pub address: SocketAddr,
    pub origin: String,
    pub secure_cookie: bool,
    pub session_ttl: Duration,
    pub csrf_secret: Zeroizing<Vec<u8>>,
    pub db: DatabaseConfig,
    pub rate_window: Duration,
    pub rate_attempts: usize,
}

pub struct DatabaseConfig {
    pub options: PgConnectOptions,
    pub max_connections: u32,
    pub min_connections: u32,
    pub acquire_timeout: Duration,
}

pub fn verified_options(raw: &str, root: Option<&str>) -> Result<PgConnectOptions, &'static str> {
    let url = Url::parse(raw).map_err(|_| "Invalid PostgreSQL connection URL")?;
    if !matches!(url.scheme(), "postgres" | "postgresql") || url.host_str().is_none() {
        return Err("Invalid PostgreSQL connection URL");
    }
    let mut options = PgConnectOptions::from_str(raw)
        .map_err(|_| "Invalid PostgreSQL connection URL")?
        .ssl_mode(PgSslMode::VerifyFull)
        .disable_statement_logging();
    if let Some(root) = root.filter(|s| !s.is_empty()) {
        options = options.ssl_root_cert(root);
    }
    Ok(options)
}

fn value(name: &str, default: &str) -> String {
    env::var(name).unwrap_or_else(|_| default.to_owned())
}
fn number<T: FromStr>(name: &str, default: &str) -> Result<T, String> {
    value(name, default)
        .parse()
        .map_err(|_| format!("Invalid {name}"))
}
fn environment() -> Result<String, String> {
    let mode = value("APP_ENV", "development");
    if !matches!(mode.as_str(), "development" | "production" | "test") {
        return Err("Invalid APP_ENV".into());
    }
    Ok(mode)
}

impl Config {
    pub fn load() -> Result<Self, String> {
        let mode = environment()?;
        let host: IpAddr = value("APP_HOST", "127.0.0.1")
            .parse()
            .map_err(|_| "Invalid APP_HOST")?;
        let port: u16 = number("APP_PORT", "8080")?;
        let origin = value("APP_ORIGIN", "http://localhost:5173");
        let parsed = Url::parse(&origin).map_err(|_| "Invalid APP_ORIGIN")?;
        if parsed.origin().ascii_serialization() != origin
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || (mode == "production" && parsed.scheme() != "https")
            || (parsed.scheme() != "https" && !(parsed.scheme() == "http" && is_local(&parsed)))
        {
            return Err(
                "APP_ORIGIN must be an exact trusted HTTPS origin or local HTTP origin".into(),
            );
        }
        let secure_cookie: bool = value(
            "COOKIE_SECURE",
            if mode == "production" {
                "true"
            } else {
                "false"
            },
        )
        .parse()
        .map_err(|_| "Invalid COOKIE_SECURE")?;
        if !cookie_allowed(secure_cookie, &mode, &parsed) {
            return Err("Insecure cookies are allowed only for local HTTP development".into());
        }
        let secret = STANDARD
            .decode(value("CSRF_SECRET", ""))
            .map_err(|_| "CSRF_SECRET must be base64")?;
        if secret.len() < 32 {
            return Err("CSRF_SECRET must contain at least 32 random bytes".into());
        }
        let hours: u64 = number("SESSION_TTL_HOURS", "24")?;
        let window: u64 = number("LOGIN_RATE_LIMIT_WINDOW_SECONDS", "900")?;
        let attempts: usize = number("LOGIN_RATE_LIMIT_MAX_ATTEMPTS", "5")?;
        if !(1..=168).contains(&hours)
            || !(1..=86400).contains(&window)
            || !(1..=100).contains(&attempts)
        {
            return Err("Invalid session or rate-limit bounds".into());
        }
        Ok(Self {
            address: SocketAddr::new(host, port),
            origin,
            secure_cookie,
            session_ttl: Duration::from_secs(hours * 3600),
            csrf_secret: Zeroizing::new(secret),
            db: DatabaseConfig::load("DATABASE_URL")?,
            rate_window: Duration::from_secs(window),
            rate_attempts: attempts,
        })
    }
}
fn is_local(url: &Url) -> bool {
    matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))
}
fn cookie_allowed(secure: bool, mode: &str, origin: &Url) -> bool {
    secure || (mode != "production" && origin.scheme() == "http" && is_local(origin))
}
impl DatabaseConfig {
    pub fn load(variable: &str) -> Result<Self, String> {
        let mode = environment()?;
        let raw = env::var(variable).map_err(|_| format!("{variable} is required"))?;
        let url = Url::parse(&raw).map_err(|_| format!("Invalid {variable}"))?;
        if !matches!(url.scheme(), "postgres" | "postgresql") || url.host_str().is_none() {
            return Err(format!("Invalid {variable}"));
        }
        let local_insecure = value("DB_ALLOW_INSECURE_LOCAL", "false")
            .parse::<bool>()
            .map_err(|_| "Invalid DB_ALLOW_INSECURE_LOCAL")?;
        if local_insecure && (mode == "production" || !is_local(&url)) {
            return Err(
                "Insecure database transport is limited to explicitly configured local testing"
                    .into(),
            );
        }
        let mut options = PgConnectOptions::from_str(&raw)
            .map_err(|_| format!("Invalid {variable}"))?
            .ssl_mode(if local_insecure {
                PgSslMode::Disable
            } else {
                PgSslMode::VerifyFull
            })
            .disable_statement_logging();
        let root = value("DATABASE_SSL_ROOT_CERT", "");
        if !root.is_empty() {
            options = options.ssl_root_cert(root);
        }
        let max = number("DB_MAX_CONNECTIONS", "5")?;
        let min = number("DB_MIN_CONNECTIONS", "0")?;
        let timeout: u64 = number("DB_ACQUIRE_TIMEOUT_SECONDS", "10")?;
        if max == 0 || max > 50 || min > max || !(1..=60).contains(&timeout) {
            return Err("Invalid database pool limits".into());
        }
        Ok(Self {
            options,
            max_connections: max,
            min_connections: min,
            acquire_timeout: Duration::from_secs(timeout),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_hosts_are_exact() {
        assert!(is_local(&Url::parse("postgres://localhost/db").unwrap()));
        assert!(!is_local(
            &Url::parse("postgres://localhost.example.org/db").unwrap()
        ));
    }
    #[test]
    fn production_requires_secure_cookies() {
        let local = Url::parse("http://localhost:5173").unwrap();
        let remote = Url::parse("https://example.com").unwrap();
        assert!(cookie_allowed(false, "development", &local));
        assert!(!cookie_allowed(false, "production", &local));
        assert!(!cookie_allowed(false, "development", &remote));
        assert!(cookie_allowed(true, "production", &remote));
    }
}
