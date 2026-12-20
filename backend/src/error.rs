use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy)]
pub struct SecurityError;
impl std::fmt::Display for SecurityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("security operation failed")
    }
}
impl std::error::Error for SecurityError {}

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: &'static str,
    pub retry_after: Option<u64>,
    field_errors: BTreeMap<String, String>,
}
#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
    message: &'static str,
    #[serde(rename = "fieldErrors", skip_serializing_if = "BTreeMap::is_empty")]
    field_errors: BTreeMap<String, String>,
}
#[derive(Serialize)]
struct Envelope {
    error: ErrorBody,
}

impl ApiError {
    fn new(status: StatusCode, code: &'static str, message: &'static str) -> Self {
        Self {
            status,
            code,
            message,
            retry_after: None,
            field_errors: BTreeMap::new(),
        }
    }
    pub fn invalid() -> Self {
        Self::new(
            StatusCode::BAD_REQUEST,
            "INVALID_REQUEST",
            "The request is invalid.",
        )
    }
    pub fn payload_too_large() -> Self {
        Self::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "PAYLOAD_TOO_LARGE",
            "The request is too large.",
        )
    }
    pub fn not_found() -> Self {
        Self::new(
            StatusCode::NOT_FOUND,
            "NOT_FOUND",
            "The requested record was not found.",
        )
    }
    pub fn business_conflict() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "CONFLICT",
            "The record changed or this action is no longer available. Refresh and try again.",
        )
    }
    pub fn product_has_history() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "PRODUCT_HAS_HISTORY",
            "This product is linked to a sale or another protected record.",
        )
    }
    pub fn product_has_guide() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "PRODUCT_HAS_GUIDE",
            "Delete the linked scent guide before deleting this product.",
        )
    }
    pub fn product_has_reservations() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "PRODUCT_HAS_RESERVATIONS",
            "Resolve the pending sale before archiving or deleting this product.",
        )
    }
    pub fn insufficient_stock() -> Self {
        Self::new(
            StatusCode::CONFLICT,
            "INSUFFICIENT_STOCK",
            "There is insufficient available stock for this operation.",
        )
    }
    pub fn validation() -> Self {
        Self::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "VALIDATION_ERROR",
            "Check the supplied fields.",
        )
    }
    pub fn field(field: &'static str, message: &'static str) -> Self {
        let mut error = Self::validation();
        error.field_errors.insert(field.into(), message.into());
        error
    }
    pub fn credentials() -> Self {
        tracing::info!("credential verification failed");
        Self::new(
            StatusCode::UNAUTHORIZED,
            "INVALID_CREDENTIALS",
            "The email or password is incorrect.",
        )
    }
    pub fn unauthenticated() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "UNAUTHENTICATED",
            "Please sign in again.",
        )
    }
    pub fn forbidden() -> Self {
        Self::new(
            StatusCode::FORBIDDEN,
            "FORBIDDEN",
            "This request is not permitted.",
        )
    }
    pub fn csrf() -> Self {
        Self::new(
            StatusCode::FORBIDDEN,
            "CSRF_INVALID",
            "The request could not be verified. Refresh and try again.",
        )
    }
    pub fn unavailable() -> Self {
        Self::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "DATABASE_UNAVAILABLE",
            "The service is temporarily unavailable.",
        )
    }
    pub fn internal() -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "INTERNAL_ERROR",
            "An unexpected error occurred.",
        )
    }
    pub fn limited(seconds: u64) -> Self {
        tracing::warn!("authentication rate limit reached");
        let mut error = Self::new(
            StatusCode::TOO_MANY_REQUESTS,
            "RATE_LIMITED",
            "Too many attempts. Try again later.",
        );
        error.retry_after = Some(seconds);
        error
    }
    pub fn database(_: sqlx::Error) -> Self {
        tracing::warn!("database operation failed");
        Self::unavailable()
    }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut response = (
            self.status,
            Json(Envelope {
                error: ErrorBody {
                    code: self.code,
                    message: self.message,
                    field_errors: self.field_errors,
                },
            }),
        )
            .into_response();
        if let Some(seconds) = self.retry_after
            && let Ok(value) = seconds.to_string().parse()
        {
            response
                .headers_mut()
                .insert(axum::http::header::RETRY_AFTER, value);
        }
        response
    }
}
