//! Explicit administrative operations shared by the CLI tools.
use crate::auth::password;
use sqlx::PgConnection;
use std::io::{self, Write};
use zeroize::Zeroizing;

pub type AdminResult<T> = Result<T, &'static str>;

pub async fn migrate(conn: &mut PgConnection) -> AdminResult<()> {
    sqlx::query("CREATE SCHEMA IF NOT EXISTS hsi")
        .execute(&mut *conn)
        .await
        .map_err(|_| "Cannot create the private HSI schema")?;
    sqlx::query("SET search_path TO hsi, pg_catalog")
        .execute(&mut *conn)
        .await
        .map_err(|_| "Cannot select the private migration schema")?;
    sqlx::migrate!("./migrations").run(conn).await.map_err(
        |_| "SQLx migration failed; review migration history and administrative privileges",
    )
}

pub async fn grant_runtime(conn: &mut PgConnection) -> AdminResult<()> {
    sqlx::raw_sql(include_str!("../ops/runtime-role.sql"))
        .execute(&mut *conn)
        .await
        .map_err(|_| "Cannot apply the restricted runtime grants")?;
    let verified: bool = sqlx::query_scalar(
        "SELECT
         NOT EXISTS (
           SELECT 1 FROM unnest(ARRAY['products','stock_movements','operation_keys','storage_cleanup','sales','sale_items','sale_events','expenses']) t
           WHERE NOT COALESCE(has_table_privilege('hsi_app', to_regclass('hsi.' || t), 'SELECT'), false)
              OR NOT COALESCE(has_table_privilege('hsi_app', to_regclass('hsi.' || t), 'INSERT'), false)
         )
         AND NOT EXISTS (
           SELECT 1 FROM unnest(ARRAY['stock_movements','operation_keys','sale_events']) t
           WHERE has_table_privilege('hsi_app', to_regclass('hsi.' || t), 'UPDATE,DELETE,TRUNCATE,REFERENCES,TRIGGER')
              OR has_any_column_privilege('hsi_app', to_regclass('hsi.' || t), 'UPDATE')
         )
         AND NOT COALESCE(has_table_privilege('hsi_app', 'hsi.products', 'DELETE,TRUNCATE,REFERENCES,TRIGGER'), true)
         AND COALESCE(has_function_privilege('hsi_app', 'hsi.delete_unused_product(uuid)', 'EXECUTE'), false)
         AND COALESCE(has_table_privilege('hsi_app', 'hsi.deleted_product_purchases', 'SELECT'), false)
         AND NOT COALESCE(has_table_privilege('hsi_app', 'hsi.sales', 'DELETE,TRUNCATE,REFERENCES,TRIGGER'), true)
         AND COALESCE(has_table_privilege('hsi_app', 'hsi.business_settings', 'SELECT'), false)
         AND COALESCE(has_column_privilege('hsi_app', 'hsi.business_settings', 'business_name', 'UPDATE'), false)
         AND COALESCE(has_column_privilege('hsi_app', 'hsi.sales', 'receipt_snapshot', 'UPDATE'), false)
         AND COALESCE(has_column_privilege('hsi_app', 'hsi.products', 'reserved', 'UPDATE'), false)
         AND COALESCE(has_column_privilege('hsi_app', 'hsi.sales', 'status', 'UPDATE'), false)
         AND COALESCE(has_column_privilege('hsi_app', 'hsi.sale_items', 'unit_cost', 'UPDATE'), false)
         AND COALESCE(has_table_privilege('hsi_app', 'hsi.sale_items', 'DELETE'), false)
         AND COALESCE(has_table_privilege('hsi_app', 'hsi.storage_cleanup', 'DELETE'), false)
         AND NOT EXISTS (
           SELECT 1 FROM unnest(ARRAY['scent_guides','scent_guide_notes','scent_guide_occasions','scent_guide_related']) t
           WHERE NOT COALESCE(has_table_privilege('hsi_app', to_regclass('hsi.' || t), 'SELECT'), false)
              OR NOT COALESCE(has_table_privilege('hsi_app', to_regclass('hsi.' || t), 'INSERT'), false)
              OR NOT COALESCE(has_table_privilege('hsi_app', to_regclass('hsi.' || t), 'DELETE'), false)
         )
         AND COALESCE(has_table_privilege('hsi_app', 'hsi.scent_occasions', 'SELECT'), false)
         AND NOT COALESCE(has_table_privilege('hsi_app', 'hsi.scent_occasions', 'INSERT,UPDATE,DELETE'), true)
         AND COALESCE(has_column_privilege('hsi_app', 'hsi.scent_guides', 'version', 'UPDATE'), false)
         AND COALESCE(has_column_privilege('hsi_app', 'hsi.business_settings', 'messenger_url', 'UPDATE'), false)"
    ).fetch_one(conn).await.map_err(|_| "Cannot verify business runtime privileges")?;
    if !verified {
        return Err("Business runtime privileges are missing or broader than expected");
    }
    Ok(())
}

pub async fn owner_exists(conn: &mut PgConnection) -> AdminResult<bool> {
    let row: (bool,) = sqlx::query_as("SELECT EXISTS(SELECT 1 FROM hsi.users)")
        .fetch_one(conn)
        .await
        .map_err(|_| "Cannot inspect the HSI owner table")?;
    Ok(row.0)
}

pub async fn provision_owner(conn: &mut PgConnection) -> AdminResult<bool> {
    if owner_exists(conn).await? {
        return Ok(false);
    }
    print!("Owner email: ");
    io::stdout()
        .flush()
        .map_err(|_| "Cannot read owner input")?;
    let mut email = String::new();
    io::stdin()
        .read_line(&mut email)
        .map_err(|_| "Cannot read owner email")?;
    let email = password::normalize_email(&email).ok_or("Invalid owner email")?;
    let password = Zeroizing::new(
        rpassword::prompt_password("New password: ").map_err(|_| "Cannot read owner password")?,
    );
    let confirmation = Zeroizing::new(
        rpassword::prompt_password("Confirm password: ")
            .map_err(|_| "Cannot read password confirmation")?,
    );
    if *password != *confirmation || !password::valid_new_password(&password) {
        return Err("Passwords must match and contain 15–128 characters");
    }
    let hash = password::hash(&password).map_err(|_| "Cannot hash the owner password")?;
    sqlx::query("INSERT INTO hsi.users (id, email, password_hash) VALUES ($1, $2, $3)")
        .bind(uuid::Uuid::new_v4())
        .bind(email)
        .bind(hash)
        .execute(conn)
        .await
        .map_err(|_| "Cannot provision owner; an owner may already exist")?;
    Ok(true)
}
