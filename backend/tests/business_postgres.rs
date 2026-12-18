//! Opt-in only. Uses a fresh disposable local database and leaves records for inspection.
use axum::{Json, extract::State};
use hsi_backend::{
    administration,
    app::AppState,
    auth::repository::Owner,
    business::{
        common::{ApiJson, ApiPath},
        inventory, products, sales,
    },
    config::{Config, DatabaseConfig},
    middleware::authentication::Authenticated,
};
use sqlx::{
    ConnectOptions, Connection, PgConnection,
    postgres::{PgConnectOptions, PgPoolOptions, PgSslMode},
};
use std::{str::FromStr, time::Duration};
use url::Url;
use uuid::Uuid;
use zeroize::Zeroizing;

fn owner() -> Authenticated {
    Authenticated {
        owner: Owner {
            id: Uuid::new_v4(),
            email: "test@example.com".into(),
            display_name: None,
        },
        session_id: Uuid::new_v4(),
    }
}
fn draft(product: Uuid, quantity: i32) -> sales::Draft {
    sales::Draft {
        items: vec![sales::Line {
            product_id: product,
            quantity,
        }],
        discount: "0".into(),
        payment_method: "cash".into(),
        amount_received: Some("1000".into()),
        payment_reference: None,
    }
}
#[tokio::test]
#[ignore = "requires TEST_BUSINESS_DATABASE_URL pointing to a fresh disposable local hsi_test_* database"]
async fn inventory_and_sale_lifecycle() {
    let raw =
        std::env::var("TEST_BUSINESS_DATABASE_URL").expect("explicit disposable test URL required");
    let url = Url::parse(&raw).map_err(|_| ()).expect("invalid test URL");
    assert!(matches!(url.scheme(), "postgres" | "postgresql"));
    assert!(matches!(
        url.host_str(),
        Some("localhost" | "127.0.0.1" | "[::1]")
    ));
    assert!(url.path().trim_start_matches('/').starts_with("hsi_test_"));
    assert!(url.query().is_none());
    let options = PgConnectOptions::from_str(&raw)
        .map_err(|_| ())
        .expect("invalid test options")
        .ssl_mode(PgSslMode::Disable)
        .disable_statement_logging();
    let mut conn = PgConnection::connect_with(&options)
        .await
        .map_err(|_| ())
        .expect("test connection failed");
    let exists: bool = sqlx::query_scalar("SELECT to_regnamespace('hsi') IS NOT NULL")
        .fetch_one(&mut conn)
        .await
        .map_err(|_| ())
        .expect("test inspection failed");
    assert!(!exists, "refusing an existing HSI schema");
    administration::migrate(&mut conn)
        .await
        .expect("test migration failed");
    conn.close()
        .await
        .map_err(|_| ())
        .expect("test connection close failed");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect_with(options.clone())
        .await
        .map_err(|_| ())
        .expect("test pool failed");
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
                acquire_timeout: Duration::from_secs(5),
            },
            rate_window: Duration::from_secs(900),
            rate_attempts: 5,
        },
        pool.clone(),
    )
    .map_err(|_| ())
    .expect("test state failed");
    let Json(product) = products::create(
        owner(),
        State(state.clone()),
        ApiJson(products::CreateProduct {
            key: Uuid::new_v4(),
            product: products::ProductInput {
                name: "Test perfume".into(),
                volume_ml: 50,
                selling_price: "100".into(),
            },
            initial_stock: 10,
            unit_cost: Some("20".into()),
        }),
    )
    .await
    .map_err(|_| ())
    .expect("product creation failed");
    let id = product.id;
    let summary = inventory::summary(owner(), State(state.clone()))
        .await
        .map_err(|_| ())
        .expect("summary failed")
        .0;
    assert_eq!(
        (
            summary.active_products,
            summary.available_stock,
            summary.out_of_stock
        ),
        (1, 10, 0)
    );
    let create = |key| sales::Create {
        key,
        draft: draft(id, 7),
        complete: false,
    };
    let (a, b) = tokio::join!(
        sales::create(
            owner(),
            State(state.clone()),
            ApiJson(create(Uuid::new_v4()))
        ),
        sales::create(
            owner(),
            State(state.clone()),
            ApiJson(create(Uuid::new_v4()))
        )
    );
    assert_ne!(
        a.is_ok(),
        b.is_ok(),
        "only one competing reservation can succeed"
    );
    let pending = a.or(b).map_err(|_| ()).expect("no reservation").0.sale;
    assert_eq!(products::find(&pool, id).await.unwrap().reserved, 7);
    let summary = inventory::summary(owner(), State(state.clone()))
        .await
        .map_err(|_| ())
        .expect("summary failed")
        .0;
    assert_eq!(
        (
            summary.active_products,
            summary.available_stock,
            summary.out_of_stock
        ),
        (1, 3, 0)
    );
    let _ = sales::cancel(owner(), State(state.clone()), ApiPath(pending.id))
        .await
        .map_err(|_| ())
        .expect("cancel failed");
    assert_eq!(products::find(&pool, id).await.unwrap().reserved, 0);
    let fully_reserved = sales::create(
        owner(),
        State(state.clone()),
        ApiJson(sales::Create {
            key: Uuid::new_v4(),
            draft: draft(id, 10),
            complete: false,
        }),
    )
    .await
    .map_err(|_| ())
    .expect("reservation failed")
    .0
    .sale;
    let summary = inventory::summary(owner(), State(state.clone()))
        .await
        .map_err(|_| ())
        .expect("summary failed")
        .0;
    assert_eq!(
        (
            summary.active_products,
            summary.available_stock,
            summary.out_of_stock
        ),
        (1, 0, 1)
    );
    let _ = sales::cancel(owner(), State(state.clone()), ApiPath(fully_reserved.id))
        .await
        .map_err(|_| ())
        .expect("cancel failed");

    let key = Uuid::new_v4();
    let create = || sales::Create {
        key,
        draft: draft(id, 4),
        complete: true,
    };
    let completed = sales::create(owner(), State(state.clone()), ApiJson(create()))
        .await
        .map_err(|_| ())
        .expect("sale failed")
        .0;
    let retry = sales::create(owner(), State(state.clone()), ApiJson(create()))
        .await
        .map_err(|_| ())
        .expect("retry failed")
        .0;
    assert_eq!(completed.sale.id, retry.sale.id);
    assert_eq!(
        completed.sale.receipt_reference,
        retry.sale.receipt_reference
    );
    assert_eq!(products::find(&pool, id).await.unwrap().stock, 6);
    let _ = inventory::restock(
        owner(),
        State(state.clone()),
        ApiPath(id),
        ApiJson(inventory::Restock {
            key: Uuid::new_v4(),
            quantity: 4,
            unit_cost: "30".into(),
            notes: None,
        }),
    )
    .await
    .map_err(|_| ())
    .expect("restock failed");
    let void_key = Uuid::new_v4();
    let action = || sales::Action {
        key: void_key,
        amount_received: None,
        reason: Some("Test reversal".into()),
    };
    let voided = sales::void_sale(
        owner(),
        State(state.clone()),
        ApiPath(completed.sale.id),
        ApiJson(action()),
    )
    .await
    .map_err(|_| ())
    .expect("void failed")
    .0;
    let _ = sales::void_sale(
        owner(),
        State(state.clone()),
        ApiPath(completed.sale.id),
        ApiJson(action()),
    )
    .await
    .map_err(|_| ())
    .expect("void retry failed");
    assert_eq!(voided.sale.status, "voided");
    assert_eq!(voided.items[0].unit_cost.to_string(), "20.00000000");
    let p = products::find(&pool, id).await.unwrap();
    assert_eq!(p.stock, 14);
    assert_eq!(p.average_cost.unwrap().to_string(), "22.85714286");
    let movements: i64 =
        sqlx::query_scalar("SELECT count(*) FROM hsi.stock_movements WHERE product_id=$1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .map_err(|_| ())
            .expect("movement count failed");
    assert_eq!(movements, 4);
    let _ = products::archive(owner(), State(state.clone()), ApiPath(id))
        .await
        .map_err(|_| ())
        .expect("archive failed");
    let summary = inventory::summary(owner(), State(state.clone()))
        .await
        .map_err(|_| ())
        .expect("summary failed")
        .0;
    assert_eq!(
        (
            summary.active_products,
            summary.available_stock,
            summary.out_of_stock
        ),
        (0, 0, 0)
    );
    let _ = products::restore(owner(), State(state), ApiPath(id))
        .await
        .map_err(|_| ())
        .expect("restore failed");
    pool.close().await;
}
