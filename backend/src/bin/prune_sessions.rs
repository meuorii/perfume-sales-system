use hsi_backend::config::DatabaseConfig;
use sqlx::{Connection, PgConnection};

#[tokio::main]
async fn main() {
    let _ = dotenvy::from_filename(".env.migration");
    if std::env::args().skip(1).collect::<Vec<_>>() != ["--confirm"] {
        eprintln!(
            "To remove up to 1000 expired sessions: cargo run --bin prune_sessions -- --confirm"
        );
        std::process::exit(2);
    }
    match prune().await {
        Ok(count) => println!("Removed {count} expired sessions."),
        Err(()) => {
            eprintln!("Session cleanup failed.");
            std::process::exit(1);
        }
    }
}
async fn prune() -> Result<u64, ()> {
    let config = DatabaseConfig::load("MIGRATION_DATABASE_URL").map_err(|_| ())?;
    let mut conn = PgConnection::connect_with(&config.options)
        .await
        .map_err(|_| ())?;
    let result = sqlx::query("DELETE FROM hsi.sessions WHERE id IN (SELECT id FROM hsi.sessions WHERE expires_at <= now() ORDER BY expires_at LIMIT 1000)")
        .execute(&mut conn).await.map_err(|_| ())?;
    Ok(result.rows_affected())
}
