pub mod common;
pub mod inventory;
pub mod products;
pub mod receipts;
pub mod sales;
pub mod storage;

use crate::app::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/products", get(products::list).post(products::create))
        .route(
            "/products/{id}",
            get(products::detail).patch(products::update),
        )
        .route("/products/{id}/archive", post(products::archive))
        .route("/products/{id}/restore", post(products::restore))
        .route("/products/{id}/restock", post(inventory::restock))
        .route("/products/{id}/adjustments", post(inventory::adjust))
        .route("/stock-movements", get(inventory::history))
        .route("/inventory/summary", get(inventory::summary))
        .route("/storage/retry-cleanup", post(storage::retry_cleanup))
        .merge(
            Router::new()
                .route(
                    "/products/{id}/image",
                    post(storage::upload)
                        .get(storage::download)
                        .delete(storage::remove),
                )
                .layer(axum::extract::DefaultBodyLimit::max(5 * 1024 * 1024)),
        )
        .route("/sales", get(sales::list).post(sales::create))
        .route("/sales/{id}", get(sales::detail).patch(sales::update))
        .route("/sales/{id}/complete", post(sales::complete))
        .route("/sales/{id}/cancel", post(sales::cancel))
        .route("/sales/{id}/void", post(sales::void_sale))
        .route("/sales/{id}/receipt", get(receipts::metadata))
        .route("/sales/{id}/receipt.pdf", get(receipts::pdf))
}
