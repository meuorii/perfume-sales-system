use hsi_backend::{administration, config::DatabaseConfig};
use sqlx::{Connection, PgConnection};

#[tokio::main]
async fn main() {
    let _ = dotenvy::from_filename(".env.migration");
    match run().await {
        Ok(true) => println!("HSI owner provisioned."),
        Ok(false) => println!("An HSI owner already exists. No changes made."),
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    }
}
async fn run() -> Result<bool, &'static str> {
    let config = DatabaseConfig::load("MIGRATION_DATABASE_URL")
        .map_err(|_| "Invalid migration configuration")?;
    let mut conn = PgConnection::connect_with(&config.options)
        .await
        .map_err(|_| "Cannot connect to the migration database")?;
    administration::provision_owner(&mut conn).await
}
