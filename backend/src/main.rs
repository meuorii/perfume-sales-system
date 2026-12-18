use hsi_backend::{
    app::AppState, business::storage, config::Config, database, router::application,
};
use std::net::SocketAddr;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_env("RUST_LOG").unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    if run().await.is_err() {
        eprintln!("HSI could not start. Check configuration and local service availability.");
        std::process::exit(1);
    }
}
async fn run() -> Result<(), ()> {
    let config = Config::load().map_err(|message| {
        tracing::error!(%message, "configuration rejected");
    })?;
    let address = config.address;
    let pool = database::pool(&config.db);
    let state = AppState::new(config, pool.clone()).map_err(|_| ())?;
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .map_err(|_| ())?;
    let cleanup_task = if state.0.storage.is_some() {
        let cleanup_state = state.clone();
        Some(tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(3600));
            loop {
                interval.tick().await;
                if storage::sweep(&cleanup_state).await.is_err() {
                    tracing::warn!("storage cleanup sweep deferred");
                }
            }
        }))
    } else {
        None
    };
    tracing::info!(%address, "HSI API listening");
    axum::serve(
        listener,
        application(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
    })
    .await
    .map_err(|_| ())?;
    if let Some(task) = cleanup_task {
        task.abort();
    }
    pool.close().await;
    tracing::info!("HSI API stopped");
    Ok(())
}
