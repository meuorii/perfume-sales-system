use crate::{app::AppState, error::ApiError};
use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;
use std::time::Duration;

#[derive(Serialize)]
struct Health {
    status: &'static str,
}
async fn live() -> Json<Health> {
    Json(Health { status: "ok" })
}
async fn ready(State(state): State<AppState>) -> Result<Json<Health>, ApiError> {
    tokio::time::timeout(Duration::from_secs(3), async {
        sqlx::query("SELECT u.id, u.credential_version, s.token_hash FROM hsi.users u LEFT JOIN hsi.sessions s ON s.user_id = u.id LIMIT 0")
            .execute(&state.0.pool).await?;
        sqlx::query("SELECT p.id, m.id, s.id, i.product_id FROM hsi.products p CROSS JOIN hsi.stock_movements m CROSS JOIN hsi.sales s CROSS JOIN hsi.sale_items i LIMIT 0")
            .execute(&state.0.pool).await
    }).await.map_err(|_| ApiError::unavailable())?.map_err(ApiError::database)?;
    Ok(Json(Health { status: "ready" }))
}
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(live))
        .route("/ready", get(ready))
}
