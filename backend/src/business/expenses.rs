use super::{
    common::{ApiJson, ApiPath, ApiQuery, claim, conflict, db, invalid, missing, money},
    financial::RangeQuery,
};
use crate::{app::AppState, error::ApiError, middleware::authentication::Authenticated};
use axum::{Json, extract::State};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const CATEGORIES: [&str; 5] = [
    "packaging",
    "marketing",
    "supplies",
    "transportation",
    "other",
];
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Expense {
    pub id: Uuid,
    pub description: String,
    pub category: String,
    pub amount: Decimal,
    pub expense_date: NaiveDate,
    pub notes: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub voided_at: Option<DateTime<Utc>>,
    pub void_reason: Option<String>,
    pub version: i64,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Input {
    pub description: String,
    pub category: String,
    pub amount: String,
    pub expense_date: NaiveDate,
    pub notes: Option<String>,
}
fn clean(s: &str, max: usize) -> Result<String, ApiError> {
    let s = s.trim();
    if s.is_empty() || s.chars().count() > max || s.chars().any(char::is_control) {
        return Err(invalid());
    }
    Ok(s.into())
}
impl Input {
    fn validated(&self) -> Result<(String, Decimal, Option<String>), ApiError> {
        if !CATEGORIES.contains(&self.category.as_str())
            || self.expense_date < NaiveDate::from_ymd_opt(2000, 1, 1).unwrap()
            || self.expense_date > NaiveDate::from_ymd_opt(2100, 12, 31).unwrap()
        {
            return Err(invalid());
        }
        let description = clean(&self.description, 160)?;
        let amount = money(&self.amount)?;
        if amount <= Decimal::ZERO {
            return Err(ApiError::field("amount", "Amount must be positive."));
        }
        let notes = self
            .notes
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|s| clean(s, 1000))
            .transpose()?;
        Ok((description, amount, notes))
    }
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Create {
    pub key: Uuid,
    pub expense: Input,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Update {
    pub version: i64,
    pub expense: Input,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Void {
    pub version: i64,
    pub reason: String,
}
#[derive(Deserialize)]
pub struct Filters {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub search: Option<String>,
    pub category: Option<String>,
    pub status: Option<String>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    items: Vec<Expense>,
    total: i64,
    active_total: Decimal,
    active_count: i64,
}
pub async fn list(
    _: Authenticated,
    State(s): State<AppState>,
    ApiQuery(q): ApiQuery<Filters>,
) -> Result<Json<Page>, ApiError> {
    let range = RangeQuery {
        from: q.from,
        to: q.to,
        page: q.page,
        limit: q.limit,
        sort: None,
    };
    let p = range.period()?;
    let (limit, offset) = range.bounds()?;
    if q.category
        .as_deref()
        .is_some_and(|v| !CATEGORIES.contains(&v))
        || q.status
            .as_deref()
            .is_some_and(|v| !matches!(v, "active" | "voided"))
        || q.search.as_ref().is_some_and(|v| v.chars().count() > 160)
    {
        return Err(invalid());
    }
    let mut tx = super::financial::read_tx(&s.0.pool).await?;
    let filter = " FROM hsi.expenses WHERE expense_date >= $1 AND expense_date < $2 AND ($3::text IS NULL OR category=$3) AND ($4::text IS NULL OR status=$4) AND strpos(lower(description),lower($5))>0";
    let search = q.search.as_deref().unwrap_or("").trim();
    let totals:(i64,Decimal,i64)=sqlx::query_as(&format!("SELECT count(*),coalesce(sum(amount) FILTER (WHERE status='active'),0),count(*) FILTER (WHERE status='active'){filter}"))
 .bind(p.from).bind(p.end()).bind(&q.category).bind(&q.status).bind(search).fetch_one(&mut *tx).await.map_err(db)?;
    let items = sqlx::query_as(&format!(
        "SELECT *{filter} ORDER BY expense_date DESC,id DESC LIMIT $6 OFFSET $7"
    ))
    .bind(p.from)
    .bind(p.end())
    .bind(&q.category)
    .bind(&q.status)
    .bind(search)
    .bind(limit)
    .bind(offset)
    .fetch_all(&mut *tx)
    .await
    .map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(Json(Page {
        items,
        total: totals.0,
        active_total: totals.1,
        active_count: totals.2,
    }))
}
pub async fn detail(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<Expense>, ApiError> {
    Ok(Json(
        sqlx::query_as("SELECT * FROM hsi.expenses WHERE id=$1")
            .bind(id)
            .fetch_optional(&s.0.pool)
            .await
            .map_err(db)?
            .ok_or_else(missing)?,
    ))
}
pub async fn create(
    _: Authenticated,
    State(s): State<AppState>,
    ApiJson(b): ApiJson<Create>,
) -> Result<Json<Expense>, ApiError> {
    let (description, amount, notes) = b.expense.validated()?;
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    let id = Uuid::new_v4();
    if let Some(existing) = claim(
        &mut tx,
        "expense.create",
        b.key,
        &serde_json::to_vec(&b).map_err(|_| ApiError::internal())?,
        id,
    )
    .await?
    {
        tx.commit().await.map_err(db)?;
        return Ok(Json(
            sqlx::query_as("SELECT * FROM hsi.expenses WHERE id=$1")
                .bind(existing)
                .fetch_one(&s.0.pool)
                .await
                .map_err(db)?,
        ));
    }
    let row=sqlx::query_as("INSERT INTO hsi.expenses(id,description,category,amount,expense_date,notes) VALUES($1,$2,$3,$4,$5,$6) RETURNING *")
 .bind(id).bind(description).bind(b.expense.category).bind(amount).bind(b.expense.expense_date).bind(notes).fetch_one(&mut *tx).await.map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(Json(row))
}
pub async fn update(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(b): ApiJson<Update>,
) -> Result<Json<Expense>, ApiError> {
    let (description, amount, notes) = b.expense.validated()?;
    let row=sqlx::query_as("UPDATE hsi.expenses SET description=$2,category=$3,amount=$4,expense_date=$5,notes=$6,updated_at=now(),version=version+1 WHERE id=$1 AND version=$7 AND status='active' RETURNING *")
 .bind(id).bind(description).bind(b.expense.category).bind(amount).bind(b.expense.expense_date).bind(notes).bind(b.version)
 .fetch_optional(&s.0.pool).await.map_err(db)?.ok_or_else(conflict)?;
    Ok(Json(row))
}
pub async fn void_expense(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(b): ApiJson<Void>,
) -> Result<Json<Expense>, ApiError> {
    let reason = clean(&b.reason, 500)?;
    let row=sqlx::query_as("UPDATE hsi.expenses SET status='voided',voided_at=now(),void_reason=$2,updated_at=now(),version=version+1 WHERE id=$1 AND version=$3 AND status='active' RETURNING *")
 .bind(id).bind(reason).bind(b.version).fetch_optional(&s.0.pool).await.map_err(db)?.ok_or_else(conflict)?;
    Ok(Json(row))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_expenses() {
        let mut v = Input {
            description: " Packaging ".into(),
            category: "packaging".into(),
            amount: "12.34".into(),
            expense_date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
            notes: None,
        };
        assert_eq!(v.validated().unwrap().0, "Packaging");
        for amount in ["0", "-1", "1.234", "1000000001"] {
            v.amount = amount.into();
            assert!(v.validated().is_err());
        }
        v.amount = "1".into();
        v.category = "unknown".into();
        assert!(v.validated().is_err());
        assert!(clean(" ", 500).is_err());
    }
}
