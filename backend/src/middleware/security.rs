use crate::{app::AppState, error::ApiError};
use axum::{
    extract::{MatchedPath, Request, State},
    http::{Method, header::ORIGIN},
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::time::{Duration, Instant};
use tracing::Instrument;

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
    let import = matches!(
        request.uri().path(),
        "/api/v1/scent-guides/import/preview" | "/api/v1/scent-guides/import/commit"
    );
    let response = if import {
        let reference = uuid::Uuid::new_v4();
        async {
            let mut response = match tokio::time::timeout(Duration::from_secs(20), next.run(request)).await {
                Ok(response) => response,
                Err(_) => {
                    tracing::warn!(elapsed_ms = start.elapsed().as_millis(), "import request timed out");
                    ApiError::unavailable().into_response()
                }
            };
            if let Ok(value) = reference.to_string().parse() {
                response.headers_mut().insert("x-request-id", value);
            }
            response
        }.instrument(tracing::info_span!("import_request", operation = "scent-guide.import", request_id = %reference)).await
    } else {
        tokio::time::timeout(Duration::from_secs(20), next.run(request))
            .await
            .map_err(|_| ApiError::unavailable())?
    };
    tracing::info!(%method, route, status = response.status().as_u16(), elapsed_ms = start.elapsed().as_millis(), "request completed");
    Ok(response)
}
