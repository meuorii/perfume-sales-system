use crate::error::ApiError;
use axum::{
    Json,
    extract::{FromRequest, FromRequestParts, Path, Query, Request},
    http::request::Parts,
};
use rust_decimal::{Decimal, RoundingStrategy};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

pub type Tx<'a> = Transaction<'a, Postgres>;
pub struct ApiJson<T>(pub T);
impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for ApiJson<T> {
    type Rejection = ApiError;
    async fn from_request(request: Request, state: &S) -> Result<Self, ApiError> {
        Json::<T>::from_request(request, state)
            .await
            .map(|Json(value)| Self(value))
            .map_err(|e| {
                if e.status() == axum::http::StatusCode::PAYLOAD_TOO_LARGE {
                    ApiError::payload_too_large()
                } else {
                    ApiError::invalid()
                }
            })
    }
}
pub struct ApiPath<T>(pub T);
impl<S: Send + Sync, T: DeserializeOwned + Send> FromRequestParts<S> for ApiPath<T> {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        Path::<T>::from_request_parts(parts, state)
            .await
            .map(|Path(value)| Self(value))
            .map_err(|_| ApiError::invalid())
    }
}
pub struct ApiQuery<T>(pub T);
impl<S: Send + Sync, T: DeserializeOwned> FromRequestParts<S> for ApiQuery<T> {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, ApiError> {
        Query::<T>::from_request_parts(parts, state)
            .await
            .map(|Query(value)| Self(value))
            .map_err(|_| ApiError::invalid())
    }
}
pub fn db(e: sqlx::Error) -> ApiError {
    ApiError::database(e)
}
pub fn conflict() -> ApiError {
    ApiError::business_conflict()
}
pub fn missing() -> ApiError {
    ApiError::not_found()
}
pub fn invalid() -> ApiError {
    ApiError::validation()
}
pub fn money(s: &str) -> Result<Decimal, ApiError> {
    let (whole, fraction) = s.split_once('.').map_or((s, None), |(w, f)| (w, Some(f)));
    if whole.is_empty()
        || whole.len() > 10
        || !whole.bytes().all(|b| b.is_ascii_digit())
        || fraction
            .is_some_and(|f| f.is_empty() || f.len() > 2 || !f.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(invalid());
    }
    let d = s.parse::<Decimal>().map_err(|_| invalid())?;
    if d.scale() > 2 || d > Decimal::from(1_000_000_000u64) {
        return Err(invalid());
    }
    Ok(d)
}
pub fn average(
    stock: i32,
    old: Option<Decimal>,
    incoming: i32,
    cost: Decimal,
) -> Result<Decimal, ApiError> {
    if stock < 0 || incoming <= 0 || stock.checked_add(incoming).is_none_or(|v| v > 100_000_000) {
        return Err(invalid());
    }
    let previous = if stock == 0 {
        Decimal::ZERO
    } else {
        old.ok_or_else(ApiError::internal)? * Decimal::from(stock)
    };
    Ok(
        ((previous + cost * Decimal::from(incoming)) / Decimal::from(stock + incoming))
            .round_dp_with_strategy(8, RoundingStrategy::MidpointAwayFromZero),
    )
}
#[derive(Deserialize, Default)]
pub struct Page {
    pub search: Option<String>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<String>,
    pub stock: Option<String>,
    pub product: Option<Uuid>,
    pub kind: Option<String>,
    pub from: Option<chrono::NaiveDate>,
    pub to: Option<chrono::NaiveDate>,
    pub payment: Option<String>,
}
impl Page {
    pub fn bounds(&self) -> Result<(i64, i64), ApiError> {
        let p = self.page.unwrap_or(1);
        let n = self.limit.unwrap_or(20);
        if !(1..=100000).contains(&p)
            || !(1..=100).contains(&n)
            || self.search.as_ref().is_some_and(|s| s.len() > 160)
        {
            return Err(invalid());
        }
        Ok((n, (p - 1) * n))
    }
    pub fn pattern(&self) -> String {
        format!(
            "%{}%",
            self.search
                .as_deref()
                .unwrap_or("")
                .trim()
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        )
    }
}
pub async fn claim(
    tx: &mut Tx<'_>,
    operation: &str,
    key: Uuid,
    payload: &[u8],
    proposed: Uuid,
) -> Result<Option<Uuid>, ApiError> {
    claim_checked(tx, operation, key, payload, proposed)
        .await
        .map_err(|e| match e {
            ClaimError::Database(e) => db(e),
            ClaimError::Conflict => conflict(),
        })
}
pub enum ClaimError {
    Database(sqlx::Error),
    Conflict,
}
pub async fn claim_checked(
    tx: &mut Tx<'_>,
    operation: &str,
    key: Uuid,
    payload: &[u8],
    proposed: Uuid,
) -> Result<Option<Uuid>, ClaimError> {
    let fingerprint = Sha256::digest(payload).to_vec();
    let inserted = sqlx::query("INSERT INTO hsi.operation_keys(operation,key,fingerprint,result_id) VALUES($1,$2,$3,$4) ON CONFLICT DO NOTHING")
        .bind(operation).bind(key).bind(&fingerprint).bind(proposed).execute(&mut **tx).await.map_err(ClaimError::Database)?.rows_affected();
    if inserted == 1 {
        return Ok(None);
    }
    let (stored, id): (Vec<u8>, Uuid) = sqlx::query_as(
        "SELECT fingerprint,result_id FROM hsi.operation_keys WHERE operation=$1 AND key=$2",
    )
    .bind(operation)
    .bind(key)
    .fetch_one(&mut **tx)
    .await
    .map_err(ClaimError::Database)?;
    if stored != fingerprint {
        return Err(ClaimError::Conflict);
    }
    Ok(Some(id))
}
pub struct MovementInput<'a> {
    pub product: Uuid,
    pub name: &'a str,
    pub kind: &'a str,
    pub quantity: i32,
    pub previous: i32,
    pub cost: Decimal,
    pub reason: &'a str,
    pub notes: Option<&'a str>,
    pub valuation: &'a str,
    pub sale: Option<Uuid>,
}
pub async fn movement(tx: &mut Tx<'_>, input: MovementInput<'_>) -> Result<(), ApiError> {
    let MovementInput {
        product,
        name,
        kind,
        quantity,
        previous,
        cost,
        reason,
        notes,
        valuation,
        sale,
    } = input;
    sqlx::query("INSERT INTO hsi.stock_movements(id,product_id,product_name,kind,quantity,previous_stock,new_stock,unit_cost,value,reason,notes,valuation,sale_id) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)")
        .bind(Uuid::new_v4()).bind(product).bind(name).bind(kind).bind(quantity).bind(previous).bind(previous+quantity)
        .bind(cost).bind(cost * Decimal::from(quantity.abs())).bind(reason).bind(notes).bind(valuation).bind(sale)
        .execute(&mut **tx).await.map_err(db)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decimal_validation() {
        assert!(money("12.34").is_ok());
        assert!(money("1.234").is_err());
        assert!(money("-1").is_err());
        assert!(money("NaN").is_err());
        assert!(money(".5").is_err());
        assert!(money("1.").is_err());
        assert_eq!(
            serde_json::to_value(money("12.34").unwrap()).unwrap(),
            "12.34"
        );
    }
    #[test]
    fn weighted_cost() {
        assert_eq!(
            average(12, Some(money("220").unwrap()), 5, money("240").unwrap())
                .unwrap()
                .to_string(),
            "225.88235294"
        );
        assert_eq!(
            average(0, None, 2, money("10").unwrap()).unwrap(),
            Decimal::from(10)
        );
        assert!(average(1, None, 1, Decimal::ONE).is_err());
    }
}
