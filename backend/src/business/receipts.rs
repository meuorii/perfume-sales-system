use super::common::ApiPath;
use super::sales::{self, Detail};
use super::settings::Snapshot;
use crate::{app::AppState, error::ApiError, middleware::authentication::Authenticated};
use axum::{
    Json,
    extract::{Query, State},
    http::{HeaderValue, header},
    response::{IntoResponse, Response},
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Receipt {
    pub display: Snapshot,
    pub reference: String,
    pub sale_reference: String,
    pub status: String,
    pub completed_at: chrono::DateTime<chrono::Utc>,
    pub items: Vec<ReceiptItem>,
    pub subtotal: Decimal,
    pub discount: Decimal,
    pub total: Decimal,
    pub payment_method: String,
    pub amount_received: Option<Decimal>,
    pub change_amount: Option<Decimal>,
    pub payment_reference: Option<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReceiptItem {
    pub name: String,
    pub volume_ml: i32,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub subtotal: Decimal,
}
fn receipt(d: Detail, display: Snapshot) -> Result<Receipt, ApiError> {
    let s = d.sale;
    if !matches!(s.status.as_str(), "completed" | "voided") {
        return Err(super::common::conflict());
    }
    Ok(Receipt {
        display,
        reference: s.receipt_reference.ok_or_else(ApiError::internal)?,
        sale_reference: s.reference,
        status: s.status,
        completed_at: s.completed_at.ok_or_else(ApiError::internal)?,
        items: d
            .items
            .into_iter()
            .map(|i| ReceiptItem {
                name: i.product_name,
                volume_ml: i.volume_ml,
                quantity: i.quantity,
                unit_price: i.unit_price,
                subtotal: i.subtotal,
            })
            .collect(),
        subtotal: s.subtotal,
        discount: s.discount,
        total: s.total,
        payment_method: s.payment_method,
        amount_received: s.amount_received,
        change_amount: s.change_amount,
        payment_reference: s.payment_reference,
    })
}
pub async fn metadata(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<Receipt>, ApiError> {
    Ok(Json(load(&s.0.pool, id).await?))
}
async fn load(pool: &sqlx::PgPool, id: Uuid) -> Result<Receipt, ApiError> {
    let detail = sales::read(pool, id).await?;
    let snapshot: Option<String> =
        sqlx::query_scalar("SELECT receipt_snapshot::text FROM hsi.sales WHERE id=$1")
            .bind(id)
            .fetch_one(pool)
            .await
            .map_err(super::common::db)?;
    receipt(
        detail,
        serde_json::from_str(&snapshot.ok_or_else(super::common::conflict)?)
            .map_err(|_| ApiError::internal())?,
    )
}
fn render(r: Receipt) -> Result<Vec<u8>, ApiError> {
    super::thermal_receipt::render(&r)
}
pub async fn pdf(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Response, ApiError> {
    let r = load(&s.0.pool, id).await?;
    let bytes = tokio::task::spawn_blocking(move || render(r))
        .await
        .map_err(|_| ApiError::internal())??;
    let disposition = HeaderValue::from_str(&format!("inline; filename=\"hsi-receipt-{id}.pdf\""))
        .map_err(|_| ApiError::internal())?;
    Ok((
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/pdf"),
            ),
            (header::CONTENT_DISPOSITION, disposition),
        ],
        bytes,
    )
        .into_response())
}

#[derive(Deserialize)]
pub struct ImagePart {
    #[serde(default = "first_part")]
    part: usize,
}

fn first_part() -> usize {
    1
}

// Bound concurrent raster allocations across all authenticated requests.
static PNG_SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);

pub async fn png(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    Query(part): Query<ImagePart>,
) -> Result<Response, ApiError> {
    let receipt = load(&s.0.pool, id).await?;
    let permit = PNG_SLOTS.try_acquire().map_err(|_| ApiError::limited(2))?;
    let (bytes, parts) = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        super::thermal_receipt::render_png(&receipt, part.part)
    })
    .await
    .map_err(|_| ApiError::internal())??;
    let disposition = HeaderValue::from_str(&format!(
        "attachment; filename=\"hsi-receipt-{id}-part-{}.png\"",
        part.part
    ))
    .map_err(|_| ApiError::internal())?;
    Ok((
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("image/png")),
            (header::CONTENT_DISPOSITION, disposition),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("private, no-store"),
            ),
            (
                axum::http::HeaderName::from_static("x-receipt-parts"),
                HeaderValue::from_str(&parts.to_string()).map_err(|_| ApiError::internal())?,
            ),
        ],
        bytes,
    )
        .into_response())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renders_unicode_receipt() {
        let r = Receipt {
            display: Snapshot {
                business_name: "HSI".into(),
                contact_number: None,
                contact_email: None,
                address: None,
                footer: None,
                legacy: false,
            },
            reference: "R-test".into(),
            sale_reference: "S-test".into(),
            status: "voided".into(),
            completed_at: chrono::Utc::now(),
            items: vec![ReceiptItem {
                name: "Perfume".into(),
                volume_ml: 50,
                quantity: 1,
                unit_price: Decimal::ONE,
                subtotal: Decimal::ONE,
            }],
            subtotal: Decimal::ONE,
            discount: Decimal::ZERO,
            total: Decimal::ONE,
            payment_method: "cash".into(),
            amount_received: Some(Decimal::ONE),
            change_amount: Some(Decimal::ZERO),
            payment_reference: None,
        };
        assert!(render(r).unwrap().starts_with(b"%PDF"));
    }
}
