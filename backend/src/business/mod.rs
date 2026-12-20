pub mod common;
pub mod expenses;
pub mod financial;
pub mod inventory;
pub mod products;
pub mod receipts;
pub mod sales;
pub mod scent_guides;
pub mod settings;
pub mod storage;
mod thermal_receipt;

use crate::app::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/public/scents", get(scent_guides::public_list))
        .route("/public/guide-info", get(scent_guides::public_info))
        .route("/public/scents/{slug}", get(scent_guides::public_detail))
        .route(
            "/public/scents/{slug}/image",
            get(scent_guides::public_image),
        )
        .merge(
            Router::new()
                .route(
                    "/scent-guides/import/preview",
                    post(scent_guides::import::preview),
                )
                .route(
                    "/scent-guides/import/commit",
                    post(scent_guides::import::commit),
                )
                .layer(axum::extract::DefaultBodyLimit::max(1024 * 1024)),
        )
        .merge(
            Router::new()
                .route(
                    "/scent-guides",
                    get(scent_guides::list).post(scent_guides::create),
                )
                .route(
                    "/scent-guides/{id}",
                    get(scent_guides::detail)
                        .patch(scent_guides::update)
                        .delete(scent_guides::delete),
                )
                .route("/scent-guides/{id}/publish", post(scent_guides::publish))
                .route(
                    "/scent-guides/{id}/unpublish",
                    post(scent_guides::unpublish),
                )
                .layer(axum::extract::DefaultBodyLimit::max(32 * 1024)),
        )
        .route(
            "/settings/inquiry",
            get(settings::inquiry).patch(settings::update_inquiry),
        )
        .route("/dashboard/summary", get(financial::summary))
        .route("/dashboard/revenue", get(financial::revenue))
        .route("/dashboard/best-sellers", get(financial::best_sellers))
        .route("/dashboard/recent-sales", get(financial::recent_sales))
        .route("/reports/financial", get(financial::summary))
        .route("/reports/products", get(financial::products))
        .route("/reports/inventory", get(financial::inventory))
        .route("/reports/financial.csv", get(financial::financial_csv))
        .route("/reports/products.csv", get(financial::products_csv))
        .route("/expenses", get(expenses::list).post(expenses::create))
        .route(
            "/expenses/{id}",
            get(expenses::detail).patch(expenses::update),
        )
        .route("/expenses/{id}/void", post(expenses::void_expense))
        .route(
            "/settings/business",
            get(settings::business).patch(settings::update_business),
        )
        .route(
            "/settings/receipts",
            get(settings::receipts).patch(settings::update_receipts),
        )
        .route("/products", get(products::list).post(products::create))
        .route(
            "/products/{id}",
            get(products::detail)
                .patch(products::update)
                .delete(products::delete),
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
        .route("/sales/{id}/receipt.png", get(receipts::png))
}
