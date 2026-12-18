use crate::{
    app::AppState,
    auth::{repository, session},
    error::ApiError,
};
use axum::{
    extract::FromRequestParts,
    http::{Method, request::Parts},
};
use uuid::Uuid;

pub struct Authenticated {
    pub owner: repository::Owner,
    pub session_id: Uuid,
}
impl FromRequestParts<AppState> for Authenticated {
    type Rejection = ApiError;
    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = session::cookie_token(&parts.headers).ok_or_else(ApiError::unauthenticated)?;
        let record = repository::session(&state.0.pool, &session::token_hash(&token))
            .await
            .map_err(ApiError::database)?
            .ok_or_else(ApiError::unauthenticated)?;
        if !matches!(parts.method, Method::GET | Method::HEAD | Method::OPTIONS) {
            let token = parts
                .headers
                .get("x-csrf-token")
                .and_then(|v| v.to_str().ok())
                .ok_or_else(ApiError::csrf)?;
            if !session::verify_csrf(&state.0.csrf_secret, record.session_id, token) {
                return Err(ApiError::csrf());
            }
        }
        Ok(Self {
            owner: record.owner(),
            session_id: record.session_id,
        })
    }
}
