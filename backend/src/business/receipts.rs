use super::common::ApiPath;
use super::sales::{self, Detail};
use super::settings::Snapshot;
use crate::{app::AppState, error::ApiError, middleware::authentication::Authenticated};
use axum::{
    Json,
    extract::State,
    http::{HeaderValue, header},
    response::{IntoResponse, Response},
};
use genpdf::Element as _;
use genpdf::{elements, fonts, style};
use rust_decimal::Decimal;
use serde::Serialize;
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
    let font = || {
        fonts::FontData::new(
            include_bytes!("../../assets/fonts/Geist-Regular.ttf").to_vec(),
            None,
        )
        .map_err(|_| ApiError::internal())
    };
    let family = fonts::FontFamily {
        regular: font()?,
        bold: font()?,
        italic: font()?,
        bold_italic: font()?,
    };
    let mut doc = genpdf::Document::new(family);
    doc.set_title("HSI Sales Acknowledgment");
    doc.set_line_spacing(1.2);
    let mut page = genpdf::SimplePageDecorator::new();
    page.set_margins(18);
    doc.set_page_decorator(page);
    doc.push(elements::Paragraph::new("hsi.").styled(style::Style::new().with_font_size(24)));
    doc.push(
        elements::Paragraph::new("Sales Acknowledgment")
            .styled(style::Style::new().with_font_size(16)),
    );
    if !r.display.legacy {
        doc.push(elements::Paragraph::new(r.display.business_name.clone()));
    }
    for value in [
        &r.display.contact_number,
        &r.display.contact_email,
        &r.display.address,
    ]
    .into_iter()
    .flatten()
    {
        doc.push(elements::Paragraph::new(value.clone()));
    }
    doc.push(elements::Break::new(1));
    if r.status == "voided" {
        doc.push(elements::Paragraph::new("VOIDED").styled(style::Style::new().bold()));
    }
    doc.push(elements::Paragraph::new(format!(
        "Receipt: {}\nSale: {}\nDate: {} (Manila)",
        r.reference,
        r.sale_reference,
        (r.completed_at + chrono::Duration::hours(8)).format("%Y-%m-%d %H:%M")
    )));
    doc.push(elements::Break::new(1));
    for i in r.items {
        doc.push(elements::Paragraph::new(format!(
            "{} · {} mL",
            i.name, i.volume_ml
        )));
        doc.push(elements::Paragraph::new(format!(
            "{} × ₱{:.2} = ₱{:.2}",
            i.quantity, i.unit_price, i.subtotal
        )));
        doc.push(elements::Break::new(0.5));
    }
    doc.push(elements::Break::new(1));
    doc.push(elements::Paragraph::new(format!(
        "Subtotal: ₱{:.2}\nDiscount: ₱{:.2}\nTotal: ₱{:.2}\nPayment: {}",
        r.subtotal, r.discount, r.total, r.payment_method
    )));
    if let Some(v) = r.amount_received {
        doc.push(elements::Paragraph::new(format!("Received: ₱{v:.2}")));
    }
    if let Some(v) = r.change_amount {
        doc.push(elements::Paragraph::new(format!("Change: ₱{v:.2}")));
    }
    if let Some(v) = r.payment_reference {
        doc.push(elements::Paragraph::new(format!("Payment reference: {v}")));
    }
    if let Some(footer) = r.display.footer {
        doc.push(elements::Break::new(1));
        doc.push(elements::Paragraph::new(footer));
    }
    let mut out = Vec::new();
    doc.render(&mut out).map_err(|_| ApiError::internal())?;
    Ok(out)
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
