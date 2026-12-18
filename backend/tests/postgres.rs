//! Explicit opt-in only. Requires a fresh, disposable local database named hsi_test_*.
//! This test leaves its schema and test records in that database for inspection.
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use hsi_backend::{
    app::AppState,
    auth::{password, repository, service, session},
    config::{Config, DatabaseConfig},
    router::application,
};
use sqlx::ConnectOptions;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgSslMode};
use std::{str::FromStr, time::Duration};
use tower::ServiceExt;
use url::Url;
use zeroize::Zeroizing;

#[tokio::test]
#[ignore = "requires explicit TEST_DATABASE_URL pointing to a fresh disposable local hsi_test_* database"]
async fn owner_and_session_lifecycle() {
    let raw = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL is required");
    let url = Url::parse(&raw).expect("invalid test URL");
    assert!(matches!(
        url.host_str(),
        Some("localhost" | "127.0.0.1" | "[::1]")
    ));
    assert!(url.path().trim_start_matches('/').starts_with("hsi_test_"));
    assert!(
        url.query().is_none(),
        "test URL must not override connection options"
    );
    let options = PgConnectOptions::from_str(&raw)
        .unwrap()
        .ssl_mode(PgSslMode::Disable)
        .disable_statement_logging();
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect_with(options.clone())
        .await
        .unwrap();
    let exists: (bool,) = sqlx::query_as("SELECT to_regnamespace('hsi') IS NOT NULL")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(
        !exists.0,
        "refusing to use a database with an existing hsi schema"
    );
    sqlx::query("CREATE SCHEMA hsi")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    let state = AppState::new(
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
                acquire_timeout: Duration::from_secs(10),
            },
            rate_window: Duration::from_secs(900),
            rate_attempts: 100,
        },
        pool.clone(),
    )
    .unwrap();
    let email = "owner@example.com";
    let old = "a long original password";
    let new = "a long replacement password";
    let hash = password::hash(old).unwrap();
    repository::insert_owner(&pool, email, &hash).await.unwrap();
    assert!(
        repository::insert_owner(&pool, "other@example.com", &hash)
            .await
            .is_err()
    );
    assert!(
        service::login(&state, email.into(), "wrong".into(), None, None)
            .await
            .is_err()
    );
    let (owner, id, token) = service::login(&state, email.into(), old.into(), None, None)
        .await
        .unwrap();
    let digest = session::token_hash(&token);
    assert!(repository::session(&pool, &digest).await.unwrap().is_some());
    let csrf = session::csrf_token(&state.0.csrf_secret, id).unwrap();
    let app = application(state.clone());
    let req = |csrf: Option<&str>| {
        let mut req = Request::builder()
            .method("POST")
            .uri("/api/v1/auth/logout")
            .header("origin", "http://localhost:5173")
            .header("cookie", format!("hsi_session={token}"));
        if let Some(value) = csrf {
            req = req.header("x-csrf-token", value);
        }
        req.body(Body::empty()).unwrap()
    };
    for invalid in [None, Some("invalid")] {
        assert_eq!(
            app.clone().oneshot(req(invalid)).await.unwrap().status(),
            StatusCode::FORBIDDEN
        );
    }
    assert_eq!(
        app.oneshot(req(Some(&csrf))).await.unwrap().status(),
        StatusCode::NO_CONTENT
    );
    assert!(repository::session(&pool, &digest).await.unwrap().is_none());
    let (_, expired_id, expired_token) =
        service::login(&state, email.into(), old.into(), None, None)
            .await
            .unwrap();
    sqlx::query("UPDATE hsi.sessions SET created_at = now() - interval '2 hours', expires_at = now() - interval '1 hour' WHERE id = $1")
        .bind(expired_id).execute(&pool).await.unwrap();
    assert!(
        repository::session(&pool, &session::token_hash(&expired_token))
            .await
            .unwrap()
            .is_none()
    );
    let (_, current_id, current_token) =
        service::login(&state, email.into(), old.into(), None, None)
            .await
            .unwrap();
    sqlx::query("UPDATE hsi.users SET is_active = false")
        .execute(&pool)
        .await
        .unwrap();
    assert!(
        repository::session(&pool, &session::token_hash(&current_token))
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        service::login(&state, email.into(), old.into(), None, None)
            .await
            .is_err()
    );
    sqlx::query("UPDATE hsi.users SET is_active = true")
        .execute(&pool)
        .await
        .unwrap();
    let (changed, concurrent) = tokio::join!(
        service::change_password(&state, owner.id, current_id, old.into(), new.into(), None),
        service::login(&state, email.into(), old.into(), None, None)
    );
    changed.unwrap();
    if let Ok((_, _, token)) = concurrent {
        assert!(
            repository::session(&pool, &session::token_hash(&token))
                .await
                .unwrap()
                .is_none()
        );
    }
    assert!(
        repository::session(&pool, &session::token_hash(&current_token))
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        service::login(&state, email.into(), old.into(), None, None)
            .await
            .is_err()
    );
    assert!(
        service::login(&state, email.into(), new.into(), None, None)
            .await
            .is_ok()
    );
    pool.close().await;
}
