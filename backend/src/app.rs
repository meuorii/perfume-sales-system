use crate::{
    auth::{password, rate_limit::Limiter},
    config::Config,
    error::SecurityError,
};
use sqlx::PgPool;
use std::sync::Arc;
use tokio::sync::Semaphore;
use zeroize::Zeroizing;

#[derive(Clone)]
pub struct AppState(pub Arc<Inner>);
pub struct Inner {
    pub pool: PgPool,
    pub origin: String,
    pub secure_cookie: bool,
    pub session_seconds: i64,
    pub csrf_secret: Zeroizing<Vec<u8>>,
    pub limiter: Limiter,
    pub password_work: Arc<Semaphore>,
    pub dummy_hash: String,
    pub storage: Option<crate::business::storage::Storage>,
}
impl AppState {
    pub fn new(config: Config, pool: PgPool) -> Result<Self, SecurityError> {
        let dummy_hash = password::hash(&crate::auth::session::new_token())?;
        Ok(Self(Arc::new(Inner {
            pool,
            origin: config.origin,
            secure_cookie: config.secure_cookie,
            session_seconds: config.session_ttl.as_secs() as i64,
            csrf_secret: config.csrf_secret,
            limiter: Limiter::new(config.rate_window, config.rate_attempts),
            password_work: Arc::new(Semaphore::new(2)),
            dummy_hash,
            storage: crate::business::storage::Storage::from_env().map_err(|_| SecurityError)?,
        })))
    }
}
