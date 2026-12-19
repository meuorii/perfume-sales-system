use super::{
    common::*,
    products::{Product, lock},
};
use crate::{app::AppState, error::ApiError, middleware::authentication::Authenticated};
use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Sale {
    pub id: Uuid,
    pub reference: String,
    pub receipt_reference: Option<String>,
    pub status: String,
    pub subtotal: Decimal,
    pub discount: Decimal,
    pub total: Decimal,
    pub payment_method: String,
    pub amount_received: Option<Decimal>,
    pub change_amount: Option<Decimal>,
    pub payment_reference: Option<String>,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub cancelled_at: Option<DateTime<Utc>>,
    pub voided_at: Option<DateTime<Utc>>,
    pub void_reason: Option<String>,
    pub version: i64,
}
#[derive(Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub product_id: Uuid,
    pub product_name: String,
    pub volume_ml: i32,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub unit_cost: Decimal,
    pub subtotal: Decimal,
}
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub status: String,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
}
#[derive(Serialize)]
pub struct Detail {
    pub sale: Sale,
    pub items: Vec<Item>,
    pub events: Vec<Event>,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Line {
    pub product_id: Uuid,
    pub quantity: i32,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Draft {
    pub items: Vec<Line>,
    pub discount: String,
    pub payment_method: String,
    pub amount_received: Option<String>,
    pub payment_reference: Option<String>,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Create {
    pub key: Uuid,
    pub draft: Draft,
    pub complete: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Update {
    pub version: i64,
    pub draft: Draft,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Action {
    pub key: Uuid,
    pub amount_received: Option<String>,
    pub reason: Option<String>,
}

pub fn totals(subtotal: Decimal, discount: Decimal) -> Result<Decimal, ApiError> {
    if subtotal > Decimal::from(1_000_000_000_000u64)
        || discount < Decimal::ZERO
        || discount > subtotal
    {
        return Err(invalid());
    }
    Ok(subtotal - discount)
}
fn payment(
    method: &str,
    received: Option<Decimal>,
    total: Decimal,
    complete: bool,
) -> Result<Option<Decimal>, ApiError> {
    if !matches!(method, "cash" | "gcash" | "bank") || (method != "cash" && received.is_some()) {
        return Err(invalid());
    }
    if method == "cash" && complete {
        let r = received.filter(|r| *r >= total).ok_or_else(invalid)?;
        return Ok(Some(r - total));
    }
    Ok(None)
}
fn reference(value: &Option<String>) -> Result<Option<&str>, ApiError> {
    let v = value.as_deref().map(str::trim).filter(|s| !s.is_empty());
    if v.is_some_and(|s| s.chars().count() > 120 || s.chars().any(char::is_control)) {
        return Err(invalid());
    }
    Ok(v)
}
fn lines(d: &Draft) -> Result<BTreeMap<Uuid, i32>, ApiError> {
    if d.items.is_empty() || d.items.len() > 100 {
        return Err(invalid());
    }
    let mut m = BTreeMap::new();
    for l in &d.items {
        if !(1..=1000000).contains(&l.quantity) || m.insert(l.product_id, l.quantity).is_some() {
            return Err(invalid());
        }
    }
    Ok(m)
}
async fn sale_lock(tx: &mut Tx<'_>, id: Uuid) -> Result<Sale, ApiError> {
    sqlx::query_as("SELECT * FROM hsi.sales WHERE id=$1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(db)?
        .ok_or_else(missing)
}
async fn items(tx: &mut Tx<'_>, id: Uuid) -> Result<Vec<Item>, ApiError> {
    sqlx::query_as("SELECT * FROM hsi.sale_items WHERE sale_id=$1 ORDER BY product_id")
        .bind(id)
        .fetch_all(&mut **tx)
        .await
        .map_err(db)
}
async fn event(
    tx: &mut Tx<'_>,
    id: Uuid,
    status: &str,
    reason: Option<&str>,
) -> Result<(), ApiError> {
    sqlx::query("INSERT INTO hsi.sale_events(id,sale_id,status,reason) VALUES($1,$2,$3,$4)")
        .bind(Uuid::new_v4())
        .bind(id)
        .bind(status)
        .bind(reason)
        .execute(&mut **tx)
        .await
        .map_err(db)?;
    Ok(())
}
async fn reserve(
    tx: &mut Tx<'_>,
    id: Uuid,
    d: &Draft,
    old: &[Item],
) -> Result<(Decimal, Decimal, Decimal, Option<Decimal>), ApiError> {
    let requested = lines(d)?;
    let previous: BTreeMap<Uuid, i32> = old.iter().map(|i| (i.product_id, i.quantity)).collect();
    let mut ids: Vec<Uuid> = requested.keys().chain(previous.keys()).copied().collect();
    ids.sort();
    ids.dedup();
    let mut snapshots: Vec<(Product, i32)> = Vec::new();
    let mut subtotal = Decimal::ZERO;
    for pid in ids {
        let p = lock(tx, pid).await?;
        let before = *previous.get(&pid).unwrap_or(&0);
        let qty = *requested.get(&pid).unwrap_or(&0);
        if p.archived_at.is_some() || qty > p.stock - p.reserved + before {
            return Err(ApiError::insufficient_stock());
        }
        if qty > 0 && p.average_cost.is_none() {
            return Err(ApiError::internal());
        }
        subtotal += p.selling_price * Decimal::from(qty);
        sqlx::query("UPDATE hsi.products SET reserved=reserved-$2+$3,version=version+1,updated_at=now() WHERE id=$1")
    .bind(pid).bind(before).bind(qty).execute(&mut **tx).await.map_err(db)?;
        if qty > 0 {
            snapshots.push((p, qty));
        }
    }
    let discount = money(&d.discount)?;
    totals(subtotal, discount)?;
    let received = d.amount_received.as_deref().map(money).transpose()?;
    payment(&d.payment_method, received, subtotal - discount, false)?;
    reference(&d.payment_reference)?;
    sqlx::query("DELETE FROM hsi.sale_items WHERE sale_id=$1")
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(db)?;
    for (p, qty) in snapshots {
        sqlx::query("INSERT INTO hsi.sale_items(sale_id,product_id,product_name,volume_ml,quantity,unit_price,unit_cost,subtotal) VALUES($1,$2,$3,$4,$5,$6,$7,$8)")
  .bind(id).bind(p.id).bind(p.name).bind(p.volume_ml).bind(qty).bind(p.selling_price).bind(p.average_cost)
  .bind(p.selling_price*Decimal::from(qty)).execute(&mut **tx).await.map_err(db)?;
    }
    Ok((subtotal, discount, subtotal - discount, received))
}
async fn finish(tx: &mut Tx<'_>, sale: &Sale, received: Option<Decimal>) -> Result<(), ApiError> {
    if sale.status != "pending" {
        return Err(conflict());
    }
    let change = payment(&sale.payment_method, received, sale.total, true)?;
    for item in items(tx, sale.id).await? {
        let p = lock(tx, item.product_id).await?;
        if p.reserved < item.quantity || p.stock < item.quantity {
            return Err(ApiError::insufficient_stock());
        }
        let cost = p.average_cost.ok_or_else(ApiError::internal)?;
        movement(
            tx,
            MovementInput {
                product: p.id,
                name: &p.name,
                kind: "sale",
                quantity: -item.quantity,
                previous: p.stock,
                cost,
                reason: "Sale",
                notes: None,
                valuation: "current_average",
                sale: Some(sale.id),
            },
        )
        .await?;
        sqlx::query("UPDATE hsi.products SET stock=stock-$2,reserved=reserved-$2,version=version+1,updated_at=now() WHERE id=$1")
  .bind(p.id).bind(item.quantity).execute(&mut **tx).await.map_err(db)?;
        sqlx::query("UPDATE hsi.sale_items SET unit_cost=$3 WHERE sale_id=$1 AND product_id=$2")
            .bind(sale.id)
            .bind(p.id)
            .bind(cost)
            .execute(&mut **tx)
            .await
            .map_err(db)?;
    }
    let receipt = format!("R-{}", sale.id.simple().to_string().to_uppercase());
    sqlx::query("UPDATE hsi.sales SET status='completed',receipt_reference=$2,completed_at=now(),receipt_snapshot=(SELECT jsonb_build_object('businessName',coalesce(receipt_name,business_name),'contactNumber',CASE WHEN receipt_show_contacts THEN contact_number END,'contactEmail',CASE WHEN receipt_show_contacts THEN contact_email END,'address',CASE WHEN receipt_show_contacts THEN business_address END,'footer',receipt_footer,'legacy',false) FROM hsi.business_settings WHERE singleton),amount_received=$3,change_amount=$4,version=version+1 WHERE id=$1")
 .bind(sale.id).bind(receipt).bind(received).bind(change).execute(&mut **tx).await.map_err(db)?;
    event(tx, sale.id, "completed", None).await
}
pub async fn read(pool: &sqlx::PgPool, id: Uuid) -> Result<Detail, ApiError> {
    let mut tx = pool.begin().await.map_err(db)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await
        .map_err(db)?;
    let sale = sqlx::query_as("SELECT * FROM hsi.sales WHERE id=$1")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db)?
        .ok_or_else(missing)?;
    let items = sqlx::query_as("SELECT * FROM hsi.sale_items WHERE sale_id=$1 ORDER BY product_id")
        .bind(id)
        .fetch_all(&mut *tx)
        .await
        .map_err(db)?;
    let events=sqlx::query_as("SELECT status,reason,created_at FROM hsi.sale_events WHERE sale_id=$1 ORDER BY created_at,id").bind(id).fetch_all(&mut *tx).await.map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(Detail {
        sale,
        items,
        events,
    })
}
pub async fn detail(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<Detail>, ApiError> {
    Ok(Json(read(&s.0.pool, id).await?))
}
pub async fn create(
    _: Authenticated,
    State(s): State<AppState>,
    ApiJson(b): ApiJson<Create>,
) -> Result<Json<Detail>, ApiError> {
    lines(&b.draft)?;
    payment(&b.draft.payment_method, None, Decimal::ZERO, false)?;
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    let id = Uuid::new_v4();
    if let Some(existing) = claim(
        &mut tx,
        "sale.create",
        b.key,
        &serde_json::to_vec(&b).map_err(|_| ApiError::internal())?,
        id,
    )
    .await?
    {
        tx.commit().await.map_err(db)?;
        return Ok(Json(read(&s.0.pool, existing).await?));
    }
    let r = format!("S-{}", id.simple().to_string().to_uppercase());
    sqlx::query("INSERT INTO hsi.sales(id,reference,status,subtotal,discount,total,payment_method) VALUES($1,$2,'pending',0,0,0,$3)")
 .bind(id).bind(r).bind(&b.draft.payment_method).execute(&mut *tx).await.map_err(db)?;
    let (sub, disc, total, received) = reserve(&mut tx, id, &b.draft, &[]).await?;
    sqlx::query("UPDATE hsi.sales SET subtotal=$2,discount=$3,total=$4,amount_received=$5,payment_reference=$6 WHERE id=$1")
 .bind(id).bind(sub).bind(disc).bind(total).bind(received).bind(reference(&b.draft.payment_reference)?).execute(&mut *tx).await.map_err(db)?;
    event(&mut tx, id, "pending", None).await?;
    if b.complete {
        let sale = sale_lock(&mut tx, id).await?;
        finish(&mut tx, &sale, received).await?;
    }
    tx.commit().await.map_err(db)?;
    Ok(Json(read(&s.0.pool, id).await?))
}
pub async fn update(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(b): ApiJson<Update>,
) -> Result<Json<Detail>, ApiError> {
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    let sale = sale_lock(&mut tx, id).await?;
    if sale.status != "pending" || sale.version != b.version {
        return Err(conflict());
    }
    let old = items(&mut tx, id).await?;
    let (sub, disc, total, received) = reserve(&mut tx, id, &b.draft, &old).await?;
    sqlx::query("UPDATE hsi.sales SET subtotal=$2,discount=$3,total=$4,payment_method=$5,amount_received=$6,payment_reference=$7,version=version+1 WHERE id=$1")
 .bind(id).bind(sub).bind(disc).bind(total).bind(b.draft.payment_method).bind(received).bind(reference(&b.draft.payment_reference)?)
 .execute(&mut *tx).await.map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(Json(read(&s.0.pool, id).await?))
}
pub async fn complete(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(b): ApiJson<Action>,
) -> Result<Json<Detail>, ApiError> {
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    if claim(
        &mut tx,
        &format!("sale.complete.{id}"),
        b.key,
        &serde_json::to_vec(&b).map_err(|_| ApiError::internal())?,
        id,
    )
    .await?
    .is_none()
    {
        let sale = sale_lock(&mut tx, id).await?;
        let received = b
            .amount_received
            .as_deref()
            .map(money)
            .transpose()?
            .or(sale.amount_received);
        finish(&mut tx, &sale, received).await?;
    }
    tx.commit().await.map_err(db)?;
    Ok(Json(read(&s.0.pool, id).await?))
}
pub async fn cancel(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<Detail>, ApiError> {
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    let sale = sale_lock(&mut tx, id).await?;
    if sale.status != "pending" {
        return Err(conflict());
    }
    for i in items(&mut tx, id).await? {
        let p = lock(&mut tx, i.product_id).await?;
        if p.reserved < i.quantity {
            return Err(ApiError::internal());
        }
        sqlx::query("UPDATE hsi.products SET reserved=reserved-$2,version=version+1,updated_at=now() WHERE id=$1").bind(p.id).bind(i.quantity).execute(&mut *tx).await.map_err(db)?;
    }
    sqlx::query(
        "UPDATE hsi.sales SET status='cancelled',cancelled_at=now(),version=version+1 WHERE id=$1",
    )
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(db)?;
    event(&mut tx, id, "cancelled", None).await?;
    tx.commit().await.map_err(db)?;
    Ok(Json(read(&s.0.pool, id).await?))
}
pub async fn void_sale(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(b): ApiJson<Action>,
) -> Result<Json<Detail>, ApiError> {
    let reason = b
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|r| !r.is_empty() && r.chars().count() <= 500 && !r.chars().any(char::is_control))
        .ok_or_else(invalid)?;
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    if claim(
        &mut tx,
        &format!("sale.void.{id}"),
        b.key,
        &serde_json::to_vec(&b).map_err(|_| ApiError::internal())?,
        id,
    )
    .await?
    .is_none()
    {
        let sale = sale_lock(&mut tx, id).await?;
        if sale.status != "completed" {
            return Err(conflict());
        }
        for i in items(&mut tx, id).await? {
            let p = lock(&mut tx, i.product_id).await?;
            let avg = average(p.stock, p.average_cost, i.quantity, i.unit_cost)?;
            movement(
                &mut tx,
                MovementInput {
                    product: p.id,
                    name: &p.name,
                    kind: "sale_void",
                    quantity: i.quantity,
                    previous: p.stock,
                    cost: i.unit_cost,
                    reason,
                    notes: None,
                    valuation: "original_sale_cost",
                    sale: Some(id),
                },
            )
            .await?;
            sqlx::query("UPDATE hsi.products SET stock=stock+$2,average_cost=$3,version=version+1,updated_at=now() WHERE id=$1")
  .bind(p.id).bind(i.quantity).bind(avg).execute(&mut *tx).await.map_err(db)?;
        }
        sqlx::query("UPDATE hsi.sales SET status='voided',voided_at=now(),void_reason=$2,version=version+1 WHERE id=$1").bind(id).bind(reason).execute(&mut *tx).await.map_err(db)?;
        event(&mut tx, id, "voided", Some(reason)).await?;
    }
    tx.commit().await.map_err(db)?;
    Ok(Json(read(&s.0.pool, id).await?))
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SalePage {
    pub items: Vec<Sale>,
    pub total: i64,
    pub completed_count: i64,
    pub completed_total: Decimal,
    pub pending_count: i64,
}
pub async fn list(
    _: Authenticated,
    State(s): State<AppState>,
    ApiQuery(q): ApiQuery<Page>,
) -> Result<Json<SalePage>, ApiError> {
    let (limit, offset) = q.bounds()?;
    if q.status
        .as_deref()
        .is_some_and(|v| !matches!(v, "pending" | "completed" | "cancelled" | "voided"))
        || q.payment
            .as_deref()
            .is_some_and(|v| !matches!(v, "cash" | "gcash" | "bank"))
        || q.from.zip(q.to).is_some_and(|(a, b)| a > b)
    {
        return Err(invalid());
    }
    let filter = " FROM hsi.sales WHERE reference ILIKE $1 AND ($2::text IS NULL OR status=$2) AND ($3::text IS NULL OR payment_method=$3) AND ($4::date IS NULL OR created_at >= ($4::date::timestamp AT TIME ZONE 'Asia/Manila')) AND ($5::date IS NULL OR created_at < (($5::date+1)::timestamp AT TIME ZONE 'Asia/Manila'))";
    let pattern = q.pattern();
    let (total,completed_count,completed_total,pending_count):(i64,i64,Decimal,i64)=sqlx::query_as(&format!("SELECT count(*),count(*) FILTER(WHERE status='completed'),COALESCE(sum(total) FILTER(WHERE status='completed'),0),count(*) FILTER(WHERE status='pending'){filter}"))
 .bind(&pattern).bind(&q.status).bind(&q.payment).bind(q.from).bind(q.to).fetch_one(&s.0.pool).await.map_err(db)?;
    let items = sqlx::query_as(&format!(
        "SELECT *{filter} ORDER BY created_at DESC,id DESC LIMIT $6 OFFSET $7"
    ))
    .bind(pattern)
    .bind(q.status)
    .bind(q.payment)
    .bind(q.from)
    .bind(q.to)
    .bind(limit)
    .bind(offset)
    .fetch_all(&s.0.pool)
    .await
    .map_err(db)?;
    Ok(Json(SalePage {
        items,
        total,
        completed_count,
        completed_total,
        pending_count,
    }))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calculations() {
        let sub = money("100.00").unwrap();
        assert_eq!(
            totals(sub, money("10").unwrap()).unwrap(),
            money("90").unwrap()
        );
        assert!(totals(sub, money("101").unwrap()).is_err());
    }
    #[test]
    fn cash_change() {
        assert_eq!(
            payment(
                "cash",
                Some(money("100").unwrap()),
                money("90").unwrap(),
                true
            )
            .unwrap(),
            Some(money("10").unwrap())
        );
        assert!(
            payment(
                "cash",
                Some(money("1").unwrap()),
                money("90").unwrap(),
                true
            )
            .is_err()
        );
        assert!(payment("gcash", Some(Decimal::ONE), Decimal::ONE, true).is_err());
    }
    #[test]
    fn duplicate_lines_rejected() {
        let d = Draft {
            items: vec![
                Line {
                    product_id: Uuid::nil(),
                    quantity: 1,
                },
                Line {
                    product_id: Uuid::nil(),
                    quantity: 1,
                },
            ],
            discount: "0".into(),
            payment_method: "cash".into(),
            amount_received: None,
            payment_reference: None,
        };
        assert!(lines(&d).is_err());
    }
}
