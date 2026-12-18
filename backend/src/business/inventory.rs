use super::{common::*, products::lock};
use crate::{app::AppState, error::ApiError, middleware::authentication::Authenticated};
use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Restock {
    pub key: Uuid,
    pub quantity: i32,
    pub unit_cost: String,
    pub notes: Option<String>,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Adjustment {
    pub key: Uuid,
    pub direction: String,
    pub reason: String,
    pub quantity: i32,
    pub notes: Option<String>,
    pub unit_cost: Option<String>,
}
fn notes(value: &Option<String>) -> Result<Option<&str>, ApiError> {
    let n = value.as_deref().map(str::trim).filter(|v| !v.is_empty());
    if n.is_some_and(|v| v.chars().count() > 500 || v.chars().any(char::is_control)) {
        return Err(invalid());
    }
    Ok(n)
}
struct Change<'a> {
    id: Uuid,
    key: Uuid,
    bytes: Vec<u8>,
    kind: &'a str,
    qty: i32,
    cost: Option<Decimal>,
    reason: &'a str,
    note: Option<&'a str>,
}
async fn change(s: AppState, input: Change<'_>) -> Result<(), ApiError> {
    let Change {
        id,
        key,
        bytes,
        kind,
        qty,
        cost,
        reason,
        note,
    } = input;
    if qty <= 0 || qty > 1000000 {
        return Err(invalid());
    }
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    if claim(&mut tx, &format!("inventory.{kind}.{id}"), key, &bytes, id)
        .await?
        .is_some()
    {
        tx.commit().await.map_err(db)?;
        return Ok(());
    }
    let p = lock(&mut tx, id).await?;
    if p.archived_at.is_some() {
        return Err(conflict());
    }
    let incoming = kind != "adjustment_out";
    let (new_stock, new_cost, unit, valuation) = if incoming {
        let c = if kind == "restock" {
            cost.ok_or_else(invalid)?
        } else {
            p.average_cost.or(cost).ok_or_else(invalid)?
        };
        (
            p.stock.checked_add(qty).ok_or_else(invalid)?,
            Some(average(p.stock, p.average_cost, qty, c)?),
            c,
            if kind == "restock" {
                "purchase_cost"
            } else if p.average_cost.is_some() {
                "current_average"
            } else {
                "supplied_cost"
            },
        )
    } else {
        if qty > p.stock - p.reserved {
            return Err(ApiError::insufficient_stock());
        }
        let c = p.average_cost.ok_or_else(ApiError::internal)?;
        (p.stock - qty, p.average_cost, c, "current_average")
    };
    movement(
        &mut tx,
        MovementInput {
            product: id,
            name: &p.name,
            kind,
            quantity: if incoming { qty } else { -qty },
            previous: p.stock,
            cost: unit,
            reason,
            notes: note,
            valuation,
            sale: None,
        },
    )
    .await?;
    sqlx::query("UPDATE hsi.products SET stock=$2,average_cost=$3,version=version+1,updated_at=now() WHERE id=$1")
 .bind(id).bind(new_stock).bind(new_cost).execute(&mut *tx).await.map_err(db)?;
    tx.commit().await.map_err(db)
}
pub async fn restock(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(b): ApiJson<Restock>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let c = money(&b.unit_cost)?;
    let n = notes(&b.notes)?;
    change(
        s,
        Change {
            id,
            key: b.key,
            bytes: serde_json::to_vec(&b).map_err(|_| ApiError::internal())?,
            kind: "restock",
            qty: b.quantity,
            cost: Some(c),
            reason: "Restock",
            note: n,
        },
    )
    .await?;
    Ok(Json(serde_json::json!({"ok":true})))
}
pub async fn adjust(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(b): ApiJson<Adjustment>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let kind = match (b.direction.as_str(), b.reason.as_str()) {
        ("in", "physical_count" | "other") => "adjustment_in",
        ("out", "damaged" | "lost" | "physical_count" | "other") => "adjustment_out",
        _ => return Err(invalid()),
    };
    let n = notes(&b.notes)?;
    if b.reason == "other" && n.is_none() {
        return Err(invalid());
    }
    let c = b.unit_cost.as_deref().map(money).transpose()?;
    change(
        s,
        Change {
            id,
            key: b.key,
            bytes: serde_json::to_vec(&b).map_err(|_| ApiError::internal())?,
            kind,
            qty: b.quantity,
            cost: c,
            reason: &b.reason,
            note: n,
        },
    )
    .await?;
    Ok(Json(serde_json::json!({"ok":true})))
}
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Movement {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub kind: String,
    pub quantity: i32,
    pub previous_stock: i32,
    pub new_stock: i32,
    pub unit_cost: Decimal,
    pub value: Decimal,
    pub reason: String,
    pub notes: Option<String>,
    pub valuation: String,
    pub sale_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}
#[derive(Serialize)]
pub struct History {
    pub items: Vec<Movement>,
    pub total: i64,
}
pub async fn history(
    _: Authenticated,
    State(s): State<AppState>,
    ApiQuery(q): ApiQuery<Page>,
) -> Result<Json<History>, ApiError> {
    let (limit, offset) = q.bounds()?;
    if q.from.zip(q.to).is_some_and(|(a, b)| a > b)
        || q.kind.as_deref().is_some_and(|v| {
            !matches!(
                v,
                "opening" | "restock" | "adjustment_in" | "adjustment_out" | "sale" | "sale_void"
            )
        })
    {
        return Err(invalid());
    }
    let filter = " FROM hsi.stock_movements WHERE ($1::uuid IS NULL OR product_id=$1) AND ($2::text IS NULL OR kind=$2) AND ($3::date IS NULL OR created_at >= ($3::date::timestamp AT TIME ZONE 'Asia/Manila')) AND ($4::date IS NULL OR created_at < (($4::date+1)::timestamp AT TIME ZONE 'Asia/Manila')) AND product_name ILIKE $5";
    let pattern = q.pattern();
    let total = sqlx::query_scalar(&format!("SELECT count(*){filter}"))
        .bind(q.product)
        .bind(&q.kind)
        .bind(q.from)
        .bind(q.to)
        .bind(&pattern)
        .fetch_one(&s.0.pool)
        .await
        .map_err(db)?;
    let items = sqlx::query_as(&format!(
        "SELECT *{filter} ORDER BY created_at DESC,id DESC LIMIT $6 OFFSET $7"
    ))
    .bind(q.product)
    .bind(q.kind)
    .bind(q.from)
    .bind(q.to)
    .bind(pattern)
    .bind(limit)
    .bind(offset)
    .fetch_all(&s.0.pool)
    .await
    .map_err(db)?;
    Ok(Json(History { items, total }))
}
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub active_products: i64,
    pub available_stock: i64,
    pub low_stock: i64,
    pub inventory_value: Decimal,
}
pub async fn summary(
    _: Authenticated,
    State(s): State<AppState>,
) -> Result<Json<Summary>, ApiError> {
    let row=sqlx::query_as("SELECT count(*) AS active_products, COALESCE(sum(stock-reserved),0)::bigint AS available_stock, count(*) FILTER (WHERE stock-reserved>0 AND stock-reserved<=low_threshold) AS low_stock, COALESCE(sum(stock*average_cost),0) AS inventory_value FROM hsi.products WHERE archived_at IS NULL")
 .fetch_one(&s.0.pool).await.map_err(db)?;
    Ok(Json(row))
}
