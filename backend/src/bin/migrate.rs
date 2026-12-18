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
    let config = DatabaseConfig::load("MIGRATION_DATABASE_URL")
        .map_err(|_| "Invalid migration configuration")?;
    let mut conn = PgConnection::connect_with(&config.options)
        .await
        .map_err(|_| "Cannot connect to the migration database")?;
    administration::migrate(&mut conn).await
}
