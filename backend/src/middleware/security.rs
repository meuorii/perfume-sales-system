use crate::{app::AppState, error::ApiError};
use axum::{
    extract::{MatchedPath, Request, State},
    http::{Method, header::ORIGIN},
    middleware::Next,
    response::Response,
};
use std::time::{Duration, Instant};

pub async fn guard(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    if !matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    ) {
        let origin = request.headers().get(ORIGIN).and_then(|v| v.to_str().ok());
        if origin != Some(state.0.origin.as_str()) {
            return Err(ApiError::forbidden());
        }
    }
    let start = Instant::now();
    let method = request.method().clone();
    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map(|p| p.as_str().to_owned())
        .unwrap_or_else(|| "unmatched".into());
    let response = tokio::time::timeout(Duration::from_secs(20), next.run(request))
        .await
        .map_err(|_| ApiError::unavailable())?;
    tracing::info!(%method, route, status = response.status().as_u16(), elapsed_ms = start.elapsed().as_millis(), "request completed");
    Ok(response)
}
