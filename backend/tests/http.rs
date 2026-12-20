use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use hsi_backend::{
    app::AppState,
    auth::repository::Owner,
    config::{Config, DatabaseConfig},
    router::application,
};
use http_body_util::BodyExt;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use std::{str::FromStr, time::Duration};
use tower::ServiceExt;
use zeroize::Zeroizing;

fn state() -> AppState {
    let options = PgConnectOptions::from_str("postgres://localhost/hsi_test_unused").unwrap();
    let pool = PgPoolOptions::new().connect_lazy_with(options.clone());
    AppState::new(
        Config {
            address: "127.0.0.1:8080".parse().unwrap(),
            origin: "http://localhost:5173".into(),
            secure_cookie: false,
            session_ttl: Duration::from_secs(3600),
            csrf_secret: Zeroizing::new(vec![7; 32]),
            db: DatabaseConfig {
                options,
                max_connections: 5,
                min_connections: 0,
                acquire_timeout: Duration::from_secs(1),
            },
            rate_window: Duration::from_secs(900),
            rate_attempts: 2,
        },
        pool,
    )
    .unwrap()
}
fn request(method: &str, path: &str, origin: Option<&str>, body: &str) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json");
    if let Some(origin) = origin {
        builder = builder.header("origin", origin);
    }
    builder.body(Body::from(body.to_owned())).unwrap()
}
#[tokio::test]
async fn routes_without_database() {
    let state = state();
    let app = application(state.clone());
    for path in [
        "/api/v1/public/scents/Bad-Slug",
        "/api/v1/public/scents/Bad-Slug/image",
    ] {
        let response = app
            .clone()
            .oneshot(request("GET", path, None, ""))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
    let invalid_filter = app
        .clone()
        .oneshot(request(
            "GET",
            "/api/v1/public/scents?sort=invalid",
            None,
            "",
        ))
        .await
        .unwrap();
    assert!(invalid_filter.status().is_client_error());
    let live = app
        .clone()
        .oneshot(request("GET", "/api/v1/health", None, ""))
        .await
        .unwrap();
    assert_eq!(live.status(), StatusCode::OK);
    let body = live.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&body).unwrap()["status"],
        "ok"
    );
    let unauth = app
        .clone()
        .oneshot(request("GET", "/api/v1/auth/session", None, ""))
        .await
        .unwrap();
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);
    let missing = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/v1/auth/change-password",
            Some("http://localhost:5173"),
            "{}",
        ))
        .await
        .unwrap();
    assert_eq!(missing.status(), StatusCode::UNAUTHORIZED);
    for (method, path) in [
        ("GET", "/api/v1/products"),
        ("GET", "/api/v1/inventory/summary"),
        ("GET", "/api/v1/sales"),
        ("GET", "/api/v1/dashboard/summary"),
        ("GET", "/api/v1/dashboard/revenue"),
        ("GET", "/api/v1/reports/financial.csv"),
        ("GET", "/api/v1/reports/products.csv"),
        ("GET", "/api/v1/expenses"),
        ("GET", "/api/v1/settings/business"),
        ("GET", "/api/v1/scent-guides"),
        ("POST", "/api/v1/scent-guides"),
        ("POST", "/api/v1/scent-guides/import/preview"),
        ("POST", "/api/v1/scent-guides/import/commit"),
        ("PATCH", "/api/v1/settings/inquiry"),
        (
            "DELETE",
            "/api/v1/scent-guides/00000000-0000-0000-0000-000000000001",
        ),
        ("POST", "/api/v1/expenses"),
        ("PATCH", "/api/v1/settings/receipts"),
        (
            "GET",
            "/api/v1/sales/00000000-0000-0000-0000-000000000001/receipt.pdf",
        ),
        ("POST", "/api/v1/products"),
        (
            "DELETE",
            "/api/v1/products/00000000-0000-0000-0000-000000000001",
        ),
        (
            "POST",
            "/api/v1/products/00000000-0000-0000-0000-000000000001/image",
        ),
    ] {
        let response = app
            .clone()
            .oneshot(request(method, path, Some("http://localhost:5173"), "{}"))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
    let forbidden = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/v1/auth/login",
            Some("https://evil.example"),
            "{}",
        ))
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);
    let delete_without_origin = app
        .clone()
        .oneshot(request(
            "DELETE",
            "/api/v1/products/00000000-0000-0000-0000-000000000001",
            None,
            "",
        ))
        .await
        .unwrap();
    assert_eq!(delete_without_origin.status(), StatusCode::FORBIDDEN);
    let malformed = app
        .clone()
        .oneshot(request(
            "POST",
            "/api/v1/auth/login",
            Some("http://localhost:5173"),
            "{",
        ))
        .await
        .unwrap();
    assert_eq!(malformed.status(), StatusCode::BAD_REQUEST);
    let body = malformed.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&body).unwrap()["error"]["code"],
        "INVALID_REQUEST"
    );
    let limiter = &state.0.limiter;
    limiter.attempt(None, "owner@example.com", "login").unwrap();
    limiter.attempt(None, "owner@example.com", "login").unwrap();
    let limited = app
        .oneshot(request(
            "POST",
            "/api/v1/auth/login",
            Some("http://localhost:5173"),
            r#"{"email":"owner@example.com","password":"anything"}"#,
        ))
        .await
        .unwrap();
    assert_eq!(limited.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(limited.headers().contains_key("retry-after"));
}
#[test]
fn owner_serialization_contains_only_public_fields() {
    let owner = Owner {
        id: uuid::Uuid::new_v4(),
        email: "owner@example.com".into(),
        display_name: None,
    };
    let value = serde_json::to_value(owner).unwrap();
    assert_eq!(value.as_object().unwrap().len(), 3);
    assert!(value.get("passwordHash").is_none());
}
