//! Opt-in only. Uses a fresh disposable local database and leaves records for inspection.
use axum::{Json, extract::State};
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use hsi_backend::{
    administration,
    app::AppState,
    auth::{
        repository::{self, Owner},
        session,
    },
    business::{
        common::{ApiJson, ApiPath, ApiQuery},
        expenses, financial, inventory, products, receipts, sales, scent_guides, settings,
    },
    config::{Config, DatabaseConfig},
    middleware::authentication::Authenticated,
    router::application,
};
use sqlx::{
    ConnectOptions, Connection, PgConnection,
    postgres::{PgConnectOptions, PgPoolOptions, PgSslMode},
};
use std::{str::FromStr, time::Duration};
use tower::ServiceExt;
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
    let today = chrono::Utc::now()
        .with_timezone(&chrono::FixedOffset::east_opt(8 * 3600).unwrap())
        .date_naive();
    let range = || financial::RangeQuery {
        from: Some(today),
        to: Some(today),
        ..Default::default()
    };
    let expense_input = || expenses::Input {
        description: "Packaging".into(),
        category: "packaging".into(),
        amount: "50.00".into(),
        expense_date: today,
        notes: None,
    };
    let expense = expenses::create(
        owner(),
        State(state.clone()),
        ApiJson(expenses::Create {
            key: Uuid::new_v4(),
            expense: expense_input(),
        }),
    )
    .await
    .map_err(|_| ())
    .expect("expense creation failed")
    .0;
    let summary = financial::summary(owner(), State(state.clone()), ApiQuery(range()))
        .await
        .map_err(|_| ())
        .expect("financial summary failed")
        .0;
    assert_eq!(summary.revenue, rust_decimal::Decimal::from(400));
    assert_eq!(summary.cogs, rust_decimal::Decimal::from(80));
    assert_eq!(summary.net_profit, rust_decimal::Decimal::from(270));
    let mut changed = expense_input();
    changed.amount = "60".into();
    let updated = expenses::update(
        owner(),
        State(state.clone()),
        ApiPath(expense.id),
        ApiJson(expenses::Update {
            version: expense.version,
            expense: changed,
        }),
    )
    .await
    .map_err(|_| ())
    .expect("expense update failed")
    .0;
    let void_request = || expenses::Void {
        version: updated.version,
        reason: "Duplicate".into(),
    };
    let _ = expenses::void_expense(
        owner(),
        State(state.clone()),
        ApiPath(expense.id),
        ApiJson(void_request()),
    )
    .await
    .map_err(|_| ())
    .expect("expense void failed");
    assert!(
        expenses::void_expense(
            owner(),
            State(state.clone()),
            ApiPath(expense.id),
            ApiJson(void_request())
        )
        .await
        .is_err()
    );
    let summary = financial::summary(owner(), State(state.clone()), ApiQuery(range()))
        .await
        .map_err(|_| ())
        .expect("financial summary failed")
        .0;
    assert_eq!(summary.operating_expenses, rust_decimal::Decimal::ZERO);
    let config = settings::business(owner(), State(state.clone()))
        .await
        .map_err(|_| ())
        .expect("settings failed")
        .0;
    let _ = settings::update_business(
        owner(),
        State(state.clone()),
        ApiJson(settings::BusinessInput {
            business_name: "Updated business".into(),
            contact_number: None,
            contact_email: None,
            business_address: None,
            version: config.version,
        }),
    )
    .await
    .map_err(|_| ())
    .expect("settings update failed");
    let receipt = receipts::metadata(owner(), State(state.clone()), ApiPath(completed.sale.id))
        .await
        .map_err(|_| ())
        .expect("receipt failed")
        .0;
    assert_eq!(receipt.display.business_name, "HSI Motivational Perfumes");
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
    let _ = products::restore(owner(), State(state.clone()), ApiPath(id))
        .await
        .map_err(|_| ())
        .expect("restore failed");
    let second = products::create(
        owner(),
        State(state.clone()),
        ApiJson(products::CreateProduct {
            key: Uuid::new_v4(),
            product: products::ProductInput {
                name: "Second perfume".into(),
                volume_ml: 50,
                selling_price: "100".into(),
            },
            initial_stock: 1,
            unit_cost: Some("30".into()),
        }),
    )
    .await
    .map_err(|_| ())
    .expect("second product failed")
    .0;
    let _ = sales::create(
        owner(),
        State(state.clone()),
        ApiJson(sales::Create {
            key: Uuid::new_v4(),
            complete: true,
            draft: sales::Draft {
                items: vec![
                    sales::Line {
                        product_id: id,
                        quantity: 1,
                    },
                    sales::Line {
                        product_id: second.id,
                        quantity: 1,
                    },
                ],
                discount: "0.01".into(),
                payment_method: "cash".into(),
                amount_received: Some("1000".into()),
                payment_reference: None,
            },
        }),
    )
    .await
    .map_err(|_| ())
    .expect("discounted sale failed");
    let report = financial::products(owner(), State(state.clone()), ApiQuery(range()))
        .await
        .map_err(|_| ())
        .expect("product report failed")
        .0;
    let report = serde_json::to_value(report).unwrap();
    let mut allocated = rust_decimal::Decimal::ZERO;
    for row in report["items"].as_array().unwrap() {
        allocated += row["revenue"]
            .as_str()
            .unwrap()
            .parse::<rust_decimal::Decimal>()
            .unwrap();
    }
    assert_eq!(
        allocated,
        "199.99".parse::<rust_decimal::Decimal>().unwrap()
    );
    let summary = financial::summary(owner(), State(state.clone()), ApiQuery(range()))
        .await
        .map_err(|_| ())
        .expect("financial summary failed")
        .0;
    assert_eq!(summary.revenue, allocated);
    assert!(summary.net_profit > rust_decimal::Decimal::ZERO);
    // All fixtures below are confined to this explicitly disposable database.
    let create_unused = || products::CreateProduct {
        key: Uuid::new_v4(),
        product: products::ProductInput {
            name: "Unused".into(),
            volume_ml: 50,
            selling_price: "100".into(),
        },
        initial_stock: 0,
        unit_cost: None,
    };
    let unused = products::create(owner(), State(state.clone()), ApiJson(create_unused()))
        .await
        .map_err(|_| ())
        .expect("unused product failed")
        .0;
    let shared = products::create(owner(), State(state.clone()), ApiJson(create_unused()))
        .await
        .map_err(|_| ())
        .expect("shared product failed")
        .0;
    let image = format!("{}.png", Uuid::new_v4());
    sqlx::query("UPDATE hsi.products SET image_key=$1 WHERE id IN ($2,$3)")
        .bind(&image)
        .bind(unused.id)
        .bind(shared.id)
        .execute(&pool)
        .await
        .unwrap();
    let _ = products::delete(owner(), State(state.clone()), ApiPath(unused.id))
        .await
        .map_err(|_| ())
        .expect("unused deletion failed");
    let queued: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM hsi.storage_cleanup WHERE object_key=$1)")
            .bind(&image)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(queued);
    assert_eq!(
        products::find(&pool, shared.id)
            .await
            .unwrap()
            .image_key
            .as_deref(),
        Some(image.as_str())
    );
    let stocked = products::create(
        owner(),
        State(state.clone()),
        ApiJson(products::CreateProduct {
            key: Uuid::new_v4(),
            product: products::ProductInput {
                name: "Opening stock".into(),
                volume_ml: 50,
                selling_price: "100".into(),
            },
            initial_stock: 3,
            unit_cost: Some("20".into()),
        }),
    )
    .await
    .map_err(|_| ())
    .expect("stocked product failed")
    .0;
    let before = financial::summary(owner(), State(state.clone()), ApiQuery(range()))
        .await
        .map_err(|_| ())
        .unwrap()
        .0
        .purchase_spend;
    let _ = products::delete(owner(), State(state.clone()), ApiPath(stocked.id))
        .await
        .map_err(|_| ())
        .expect("stocked deletion failed");
    let after = financial::summary(owner(), State(state.clone()), ApiQuery(range()))
        .await
        .map_err(|_| ())
        .unwrap()
        .0
        .purchase_spend;
    assert_eq!(before, after);
    for kind in ["opening", "restock", "adjustment_in", "adjustment_out"] {
        let item = products::create(owner(), State(state.clone()), ApiJson(create_unused()))
            .await
            .map_err(|_| ())
            .expect("history product failed")
            .0;
        let movement_id = Uuid::new_v4();
        let outgoing = kind == "adjustment_out";
        sqlx::query("INSERT INTO hsi.stock_movements(id,product_id,product_name,kind,quantity,previous_stock,new_stock,unit_cost,value,reason,valuation) VALUES($1,$2,'Fixture',$3,$4,$5,$6,1,1,'Fixture',$7)")
            .bind(movement_id).bind(item.id).bind(kind).bind(if outgoing {-1} else {1})
            .bind(if outgoing {1} else {0}).bind(if outgoing {0} else {1})
            .bind(if matches!(kind,"opening" | "restock") {"purchase_cost"} else {"current_average"})
            .execute(&pool).await.unwrap();
        let before = financial::summary(owner(), State(state.clone()), ApiQuery(range()))
            .await
            .map_err(|_| ())
            .unwrap()
            .0
            .purchase_spend;
        let _ = products::delete(owner(), State(state.clone()), ApiPath(item.id))
            .await
            .map_err(|_| ())
            .expect("inventory deletion failed");
        let after = financial::summary(owner(), State(state.clone()), ApiQuery(range()))
            .await
            .map_err(|_| ())
            .unwrap()
            .0
            .purchase_spend;
        assert_eq!(before, after);
        let remains: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM hsi.stock_movements WHERE id=$1)")
                .bind(movement_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(!remains);
    }
    sqlx::query("UPDATE hsi.products SET stock=1,reserved=1,average_cost=1 WHERE id=$1")
        .bind(shared.id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        products::delete(owner(), State(state.clone()), ApiPath(shared.id))
            .await
            .err()
            .unwrap()
            .code,
        "PRODUCT_HAS_RESERVATIONS"
    );
    let referenced = products::create(owner(), State(state.clone()), ApiJson(create_unused()))
        .await
        .map_err(|_| ())
        .expect("referenced product failed")
        .0;
    let sale_id = Uuid::new_v4();
    sqlx::query("INSERT INTO hsi.sales(id,reference,status,subtotal,discount,total,payment_method) VALUES($1,$2,'pending',1,0,1,'cash')")
        .bind(sale_id).bind(sale_id.to_string()).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO hsi.sale_items(sale_id,product_id,product_name,volume_ml,quantity,unit_price,unit_cost,subtotal) VALUES($1,$2,'Snapshot',50,1,1,0,1)")
        .bind(sale_id).bind(referenced.id).execute(&pool).await.unwrap();
    for status in ["pending", "cancelled", "completed", "voided"] {
        sqlx::query("UPDATE hsi.sales SET status=$2,completed_at=CASE WHEN $2 IN ('completed','voided') THEN now() ELSE NULL END,receipt_reference=CASE WHEN $2 IN ('completed','voided') THEN reference ELSE NULL END,voided_at=CASE WHEN $2='voided' THEN now() ELSE NULL END,void_reason=CASE WHEN $2='voided' THEN 'Fixture' ELSE NULL END WHERE id=$1")
            .bind(sale_id).bind(status).execute(&pool).await.unwrap();
        assert_eq!(
            products::delete(owner(), State(state.clone()), ApiPath(referenced.id))
                .await
                .err()
                .unwrap()
                .code,
            "PRODUCT_HAS_HISTORY"
        );
    }
    let movement_only = products::create(owner(), State(state.clone()), ApiJson(create_unused()))
        .await
        .map_err(|_| ())
        .unwrap()
        .0;
    sqlx::query("INSERT INTO hsi.stock_movements(id,product_id,product_name,kind,quantity,previous_stock,new_stock,unit_cost,value,reason,valuation,sale_id) VALUES($1,$2,'Fixture','sale',-1,1,0,1,1,'Fixture','current_average',$3)")
        .bind(Uuid::new_v4()).bind(movement_only.id).bind(sale_id).execute(&pool).await.unwrap();
    assert_eq!(
        products::delete(owner(), State(state.clone()), ApiPath(movement_only.id))
            .await
            .err()
            .unwrap()
            .code,
        "PRODUCT_HAS_HISTORY"
    );
    // A foreign-key failure after movement removal rolls back the entire operation.
    let protected = products::create(owner(), State(state.clone()), ApiJson(create_unused()))
        .await
        .map_err(|_| ())
        .unwrap()
        .0;
    sqlx::query("INSERT INTO hsi.stock_movements(id,product_id,product_name,kind,quantity,previous_stock,new_stock,unit_cost,value,reason,valuation) VALUES($1,$2,'Fixture','opening',1,0,1,1,1,'Fixture','purchase_cost')")
        .bind(Uuid::new_v4()).bind(protected.id).execute(&pool).await.unwrap();
    sqlx::query(
        "CREATE TABLE hsi.test_protected_product(product_id uuid REFERENCES hsi.products(id))",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO hsi.test_protected_product VALUES($1)")
        .bind(protected.id)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        products::delete(owner(), State(state.clone()), ApiPath(protected.id))
            .await
            .err()
            .unwrap()
            .code,
        "PRODUCT_HAS_HISTORY"
    );
    let intact: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM hsi.stock_movements WHERE product_id=$1)")
            .bind(protected.id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(intact);
    let (deletion, sale) = tokio::join!(
        products::delete(owner(), State(state.clone()), ApiPath(id)),
        sales::create(
            owner(),
            State(state.clone()),
            ApiJson(sales::Create {
                key: Uuid::new_v4(),
                draft: draft(id, 1),
                complete: true,
            })
        ),
    );
    assert_eq!(deletion.err().unwrap().code, "PRODUCT_HAS_HISTORY");
    assert!(sale.is_ok());
    // An authenticated DELETE without a CSRF token must be rejected before the handler.
    repository::insert_owner(&pool, "owner@example.com", "test-fixture")
        .await
        .unwrap();
    let user_id: Uuid = sqlx::query_scalar("SELECT id FROM hsi.users")
        .fetch_one(&pool)
        .await
        .unwrap();
    let token = session::new_token();
    let mut conn = pool.acquire().await.unwrap();
    repository::insert_session(
        &mut conn,
        Uuid::new_v4(),
        user_id,
        &session::token_hash(&token),
        chrono::Utc::now() + chrono::Duration::hours(1),
    )
    .await
    .unwrap();
    drop(conn);
    let response = application(state.clone())
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/v1/products/{}", shared.id))
                .header("origin", "http://localhost:5173")
                .header("cookie", format!("hsi_session={token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    // Guide lifecycle uses synthetic product metadata only. No Storage requests are made.
    let scent_product = products::create(owner(), State(state.clone()), ApiJson(create_unused()))
        .await
        .unwrap()
        .0;
    let guide_input = || scent_guides::GuideInput {
        product_id: scent_product.id,
        slug: "fixture-scent".into(),
        short_description: "Short".into(),
        description: "Full".into(),
        scent_profile: "Fresh".into(),
        weather_rating: Some(3),
        main_notes: vec!["Apple".into()],
        best_for: vec!["everyday".into()],
        related_ids: vec![],
        is_featured: true,
        sort_order: 0,
        version: None,
    };
    let guide = scent_guides::create(owner(), State(state.clone()), ApiJson(guide_input()))
        .await
        .unwrap()
        .0;
    assert!(
        scent_guides::create(owner(), State(state.clone()), ApiJson(guide_input()))
            .await
            .is_err()
    );
    assert!(
        scent_guides::public_detail(State(state.clone()), ApiPath(guide.slug.clone()))
            .await
            .is_err()
    );
    assert!(
        scent_guides::public_image(State(state.clone()), ApiPath(guide.slug.clone()))
            .await
            .is_err()
    );
    assert!(
        scent_guides::publish(
            owner(),
            State(state.clone()),
            ApiPath(guide.id),
            ApiJson(scent_guides::Version {
                version: guide.version
            })
        )
        .await
        .is_err()
    );
    sqlx::query("UPDATE hsi.products SET image_key=$1 WHERE id=$2")
        .bind(format!("{}.png", Uuid::new_v4()))
        .bind(scent_product.id)
        .execute(&pool)
        .await
        .unwrap();
    let published = scent_guides::publish(
        owner(),
        State(state.clone()),
        ApiPath(guide.id),
        ApiJson(scent_guides::Version {
            version: guide.version,
        }),
    )
    .await
    .unwrap()
    .0;
    assert_eq!(published.status, "published");
    let public = scent_guides::public_detail(State(state.clone()), ApiPath(guide.slug.clone()))
        .await
        .unwrap()
        .0;
    assert_eq!(public["scent"]["availability"], "out_of_stock");
    assert!(public["scent"].get("stock").is_none());
    assert!(
        scent_guides::unpublish(
            owner(),
            State(state.clone()),
            ApiPath(guide.id),
            ApiJson(scent_guides::Version {
                version: guide.version
            })
        )
        .await
        .is_err()
    );
    let mut self_reference = guide_input();
    self_reference.version = Some(published.version);
    self_reference.related_ids = vec![guide.id];
    assert!(
        scent_guides::update(
            owner(),
            State(state.clone()),
            ApiPath(guide.id),
            ApiJson(self_reference)
        )
        .await
        .is_err()
    );
    sqlx::query("UPDATE hsi.products SET archived_at=now() WHERE id=$1")
        .bind(scent_product.id)
        .execute(&pool)
        .await
        .unwrap();
    assert!(
        scent_guides::public_detail(State(state.clone()), ApiPath(guide.slug.clone()))
            .await
            .is_err()
    );
    let draft = scent_guides::unpublish(
        owner(),
        State(state.clone()),
        ApiPath(guide.id),
        ApiJson(scent_guides::Version {
            version: published.version,
        }),
    )
    .await
    .unwrap()
    .0;
    let _ = scent_guides::delete(
        owner(),
        State(state.clone()),
        ApiPath(guide.id),
        ApiJson(scent_guides::Version {
            version: draft.version,
        }),
    )
    .await
    .unwrap();
    assert!(
        scent_guides::public_detail(State(state.clone()), ApiPath(guide.slug))
            .await
            .is_err()
    );
    pool.close().await;
}
