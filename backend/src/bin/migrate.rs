use hsi_backend::{administration, config::DatabaseConfig};
use sqlx::{Connection, PgConnection};

#[tokio::main]
async fn main() {
    let _ = dotenvy::from_filename(".env.migration");
    if std::env::args().skip(1).collect::<Vec<_>>() != ["--apply"] {
        eprintln!("Review the target and migrations, then run: cargo run --bin migrate -- --apply");
        std::process::exit(2);
    }
    match run().await {
        Ok(()) => println!("HSI migrations applied."),
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    }
}
async fn run() -> Result<(), &'static str> {
    let mut config = DatabaseConfig::load("MIGRATION_DATABASE_URL")
        .map_err(|_| "Invalid migration configuration")?;
    // Read only the shared certificate path from the runtime file.
    if std::env::var_os("DATABASE_SSL_ROOT_CERT").is_none()
        && let Ok(entries) = dotenvy::from_filename_iter(".env")
    {
        for (key, value) in entries.flatten() {
            if key == "DATABASE_SSL_ROOT_CERT" && !value.is_empty() {
                config.options = config.options.ssl_root_cert(value);
                break;
            }
        }
    }
    let mut conn = PgConnection::connect_with(&config.options)
        .await
        .map_err(|_| "Cannot connect to the migration database")?;
    administration::migrate(&mut conn).await?;
    administration::grant_runtime(&mut conn).await
}
