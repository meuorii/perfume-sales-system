use crate::error::ApiError;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    net::IpAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

struct Bucket {
    started: Instant,
    count: usize,
}
struct Inner {
    buckets: HashMap<String, Bucket>,
    global: Bucket,
}
pub struct Limiter {
    inner: Mutex<Inner>,
    window: Duration,
    max: usize,
}
const MAX_KEYS: usize = 4096;

impl Limiter {
    pub fn new(window: Duration, max: usize) -> Self {
        Self {
            inner: Mutex::new(Inner {
                buckets: HashMap::new(),
                global: Bucket {
                    started: Instant::now(),
                    count: 0,
                },
            }),
            window,
            max,
        }
    }
    pub fn attempt(&self, ip: Option<IpAddr>, account: &str, action: &str) -> Result<(), ApiError> {
        let now = Instant::now();
        let mut inner = self.inner.lock().map_err(|_| ApiError::unavailable())?;
        inner
            .buckets
            .retain(|_, b| now.duration_since(b.started) < self.window);
        if now.duration_since(inner.global.started) >= self.window {
            inner.global = Bucket {
                started: now,
                count: 0,
            };
        }
        let retry = |start: Instant| {
            self.window
                .saturating_sub(now.duration_since(start))
                .as_secs()
                .max(1)
        };
        if inner.global.count >= self.max * 20 {
            return Err(ApiError::limited(retry(inner.global.started)));
        }
        let account_digest = format!("{:x}", Sha256::digest(account.as_bytes()));
        let keys = [
            format!(
                "{action}:ip:{}",
                ip.map(|v| v.to_string())
                    .unwrap_or_else(|| "unknown".into())
            ),
            format!("{action}:account:{account_digest}"),
        ];
        for key in &keys {
            if let Some(bucket) = inner.buckets.get(key)
                && bucket.count >= self.max
            {
                return Err(ApiError::limited(retry(bucket.started)));
            }
        }
        let new_keys = keys
            .iter()
            .filter(|key| !inner.buckets.contains_key(*key))
            .count();
        if inner.buckets.len() + new_keys > MAX_KEYS {
            return Err(ApiError::limited(self.window.as_secs()));
        }
        inner.global.count += 1;
        for key in keys {
            inner
                .buckets
                .entry(key)
                .or_insert(Bucket {
                    started: now,
                    count: 0,
                })
                .count += 1;
        }
        Ok(())
    }
    pub fn success(&self, ip: Option<IpAddr>, account: &str, action: &str) {
        if let Ok(mut inner) = self.inner.lock() {
            let digest = format!("{:x}", Sha256::digest(account.as_bytes()));
            inner.buckets.remove(&format!("{action}:account:{digest}"));
            inner.buckets.remove(&format!(
                "{action}:ip:{}",
                ip.map(|v| v.to_string())
                    .unwrap_or_else(|| "unknown".into())
            ));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits_and_expires() {
        let limiter = Limiter::new(Duration::from_millis(20), 2);
        assert!(limiter.attempt(None, "a", "login").is_ok());
        assert!(limiter.attempt(None, "a", "login").is_ok());
        assert_eq!(
            limiter.attempt(None, "a", "login").unwrap_err().status,
            axum::http::StatusCode::TOO_MANY_REQUESTS
        );
        std::thread::sleep(Duration::from_millis(25));
        assert!(limiter.attempt(None, "a", "login").is_ok());
    }
}
