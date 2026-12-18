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
        .execute(conn)
        .await
        .map_err(|_| "Cannot apply the restricted runtime grants")?;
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
