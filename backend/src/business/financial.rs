use super::common::{ApiQuery, db, invalid};
use crate::{app::AppState, error::ApiError, middleware::authentication::Authenticated};
use axum::{
    Json,
    extract::State,
    http::{HeaderValue, header},
    response::{IntoResponse, Response},
};
use chrono::{Datelike, Duration, FixedOffset, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

#[derive(Deserialize, Default)]
pub struct RangeQuery {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub sort: Option<String>,
}
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Period {
    pub from: NaiveDate,
    pub to: NaiveDate,
}
impl RangeQuery {
    pub fn period(&self) -> Result<Period, ApiError> {
        let today = Utc::now()
            .with_timezone(&FixedOffset::east_opt(8 * 3600).unwrap())
            .date_naive();
        let from = self.from.unwrap_or_else(|| today.with_day(1).unwrap());
        let to = self.to.unwrap_or(today);
        if from.year() < 2000 || to.year() > 2100 || to < from || (to - from).num_days() > 3660 {
            return Err(invalid());
        }
        Ok(Period { from, to })
    }
    pub fn bounds(&self) -> Result<(i64, i64), ApiError> {
        let p = self.page.unwrap_or(1);
        let n = self.limit.unwrap_or(20);
        if !(1..=100000).contains(&p) || !(1..=100).contains(&n) {
            return Err(invalid());
        }
        Ok((n, (p - 1) * n))
    }
}
impl Period {
    pub fn end(self) -> NaiveDate {
        self.to + Duration::days(1)
    }
}
pub async fn read_tx(pool: &PgPool) -> Result<Transaction<'_, Postgres>, ApiError> {
    let mut tx = pool.begin().await.map_err(db)?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *tx)
        .await
        .map_err(db)?;
    Ok(tx)
}
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
struct Totals {
    revenue: Decimal,
    cogs: Decimal,
    expenses: Decimal,
    completed_sales: i64,
}
fn profits(revenue: Decimal, cogs: Decimal, expenses: Decimal) -> (Decimal, Decimal) {
    let gross = revenue - cogs;
    (gross, gross - expenses)
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub period: Period,
    pub revenue: Decimal,
    pub cogs: Decimal,
    pub gross_profit: Decimal,
    pub operating_expenses: Decimal,
    pub net_profit: Decimal,
    pub completed_sales: i64,
    pub available_stock: i64,
    pub purchase_spend: Decimal,
}
async fn totals(tx: &mut Transaction<'_, Postgres>, p: Period) -> Result<Summary, ApiError> {
    let t:Totals=sqlx::query_as("WITH recognized AS (SELECT id,total FROM hsi.sales WHERE status='completed' AND completed_at >= ($1::date::timestamp AT TIME ZONE 'Asia/Manila') AND completed_at < ($2::date::timestamp AT TIME ZONE 'Asia/Manila')) SELECT coalesce((SELECT sum(total) FROM recognized),0) AS revenue, coalesce((SELECT sum(i.unit_cost*i.quantity) FROM hsi.sale_items i JOIN recognized r ON r.id=i.sale_id),0) AS cogs, coalesce((SELECT sum(amount) FROM hsi.expenses WHERE status='active' AND expense_date >= $1 AND expense_date < $2),0) AS expenses, (SELECT count(*) FROM recognized) AS completed_sales")
 .bind(p.from).bind(p.end()).fetch_one(&mut **tx).await.map_err(db)?;
    let stock:i64=sqlx::query_scalar("SELECT coalesce(sum(stock-reserved),0)::bigint FROM hsi.products WHERE archived_at IS NULL").fetch_one(&mut **tx).await.map_err(db)?;
    let spend:Decimal=sqlx::query_scalar("SELECT coalesce(sum(value),0) FROM (
        SELECT value,created_at FROM hsi.stock_movements WHERE kind IN ('opening','restock') AND valuation='purchase_cost'
        UNION ALL SELECT value,created_at FROM hsi.deleted_product_purchases
        ) purchases WHERE created_at >= ($1::date::timestamp AT TIME ZONE 'Asia/Manila') AND created_at < ($2::date::timestamp AT TIME ZONE 'Asia/Manila')")
 .bind(p.from).bind(p.end()).fetch_one(&mut **tx).await.map_err(db)?;
    let (gross_profit, net_profit) = profits(t.revenue, t.cogs, t.expenses);
    Ok(Summary {
        period: p,
        revenue: t.revenue,
        cogs: t.cogs,
        gross_profit,
        operating_expenses: t.expenses,
        net_profit,
        completed_sales: t.completed_sales,
        available_stock: stock,
        purchase_spend: spend,
    })
}
pub async fn summary(
    _: Authenticated,
    State(s): State<AppState>,
    ApiQuery(q): ApiQuery<RangeQuery>,
) -> Result<Json<Summary>, ApiError> {
    let p = q.period()?;
    let mut tx = read_tx(&s.0.pool).await?;
    let result = totals(&mut tx, p).await?;
    tx.commit().await.map_err(db)?;
    Ok(Json(result))
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bucket {
    label: String,
    revenue: Decimal,
    cogs: Decimal,
    expenses: Decimal,
}
#[derive(sqlx::FromRow)]
struct Day {
    day: NaiveDate,
    revenue: Decimal,
    cogs: Decimal,
    expenses: Decimal,
}
pub async fn revenue(
    _: Authenticated,
    State(s): State<AppState>,
    ApiQuery(q): ApiQuery<RangeQuery>,
) -> Result<Json<Vec<Bucket>>, ApiError> {
    let p = q.period()?;
    let days:Vec<Day>=sqlx::query_as("WITH r AS (SELECT id,total,(completed_at AT TIME ZONE 'Asia/Manila')::date AS day FROM hsi.sales WHERE status='completed' AND completed_at >= ($1::date::timestamp AT TIME ZONE 'Asia/Manila') AND completed_at < ($2::date::timestamp AT TIME ZONE 'Asia/Manila')), v AS (SELECT day,sum(total) AS revenue,0::numeric AS cogs,0::numeric AS expenses FROM r GROUP BY day UNION ALL SELECT r.day,0,sum(i.unit_cost*i.quantity),0 FROM r JOIN hsi.sale_items i ON i.sale_id=r.id GROUP BY r.day UNION ALL SELECT expense_date,0,0,sum(amount) FROM hsi.expenses WHERE status='active' AND expense_date >= $1 AND expense_date < $2 GROUP BY expense_date) SELECT day,sum(revenue) AS revenue,sum(cogs) AS cogs,sum(expenses) AS expenses FROM v GROUP BY day ORDER BY day")
 .bind(p.from).bind(p.end()).fetch_all(&s.0.pool).await.map_err(db)?;
    let monthly = (p.to - p.from).num_days() > 90;
    let mut buckets = std::collections::BTreeMap::<String, Bucket>::new();
    let mut day = p.from;
    while day <= p.to {
        let label = if monthly {
            day.format("%Y-%m").to_string()
        } else {
            day.to_string()
        };
        buckets.entry(label.clone()).or_insert(Bucket {
            label,
            revenue: Decimal::ZERO,
            cogs: Decimal::ZERO,
            expenses: Decimal::ZERO,
        });
        day += Duration::days(1);
    }
    for d in days {
        let key = if monthly {
            d.day.format("%Y-%m").to_string()
        } else {
            d.day.to_string()
        };
        if let Some(b) = buckets.get_mut(&key) {
            b.revenue += d.revenue;
            b.cogs += d.cogs;
            b.expenses += d.expenses;
        }
    }
    Ok(Json(buckets.into_values().collect()))
}

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ProductPerformance {
    pub product_id: Uuid,
    pub product_name: String,
    pub units: i64,
    pub revenue: Decimal,
    pub cogs: Decimal,
    pub gross_profit: Decimal,
}
// Largest remainder allocation in cents. Ties use product ID, so each sale reconciles exactly.
const PRODUCT_CTE:&str = "WITH recognized AS (
 SELECT id,total,subtotal,completed_at FROM hsi.sales WHERE status='completed'
 AND completed_at >= ($1::date::timestamp AT TIME ZONE 'Asia/Manila') AND completed_at < ($2::date::timestamp AT TIME ZONE 'Asia/Manila')
), shares AS (
 SELECT i.*,r.completed_at,r.total*100 AS cents,
 div(r.total*100*i.subtotal,r.subtotal) AS base,
 mod(r.total*100*i.subtotal,r.subtotal) AS remainder
 FROM hsi.sale_items i JOIN recognized r ON r.id=i.sale_id WHERE r.subtotal>0
), ranked AS (
 SELECT *,row_number() OVER (PARTITION BY sale_id ORDER BY remainder DESC,product_id) AS rank,
 cents-sum(base) OVER (PARTITION BY sale_id) AS residual FROM shares
), products AS (
 SELECT product_id,(array_agg(product_name ORDER BY completed_at DESC,sale_id DESC))[1] AS product_name,
 sum(quantity)::bigint AS units,sum((base+CASE WHEN rank<=residual THEN 1 ELSE 0 END)/100) AS revenue,
 sum(unit_cost*quantity) AS cogs,
 sum((base+CASE WHEN rank<=residual THEN 1 ELSE 0 END)/100)-sum(unit_cost*quantity) AS gross_profit
 FROM ranked GROUP BY product_id
) ";
async fn product_rows(
    tx: &mut Transaction<'_, Postgres>,
    p: Period,
    sort: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<ProductPerformance>, ApiError> {
    let order = match sort.unwrap_or("units") {
        "units" => "units DESC",
        "revenue" => "revenue DESC",
        "cogs" => "cogs DESC",
        "profit" => "gross_profit DESC",
        "name" => "product_name ASC",
        _ => return Err(invalid()),
    };
    sqlx::query_as(&format!(
        "{PRODUCT_CTE} SELECT * FROM products ORDER BY {order},product_id LIMIT $3 OFFSET $4"
    ))
    .bind(p.from)
    .bind(p.end())
    .bind(limit)
    .bind(offset)
    .fetch_all(&mut **tx)
    .await
    .map_err(db)
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductPage {
    items: Vec<ProductPerformance>,
    total: i64,
}
pub async fn products(
    _: Authenticated,
    State(s): State<AppState>,
    ApiQuery(q): ApiQuery<RangeQuery>,
) -> Result<Json<ProductPage>, ApiError> {
    let p = q.period()?;
    let (n, o) = q.bounds()?;
    let mut tx = read_tx(&s.0.pool).await?;
    let total = sqlx::query_scalar(&format!("{PRODUCT_CTE} SELECT count(*) FROM products"))
        .bind(p.from)
        .bind(p.end())
        .fetch_one(&mut *tx)
        .await
        .map_err(db)?;
    let items = product_rows(&mut tx, p, q.sort.as_deref(), n, o).await?;
    tx.commit().await.map_err(db)?;
    Ok(Json(ProductPage { items, total }))
}
pub async fn best_sellers(
    _: Authenticated,
    State(s): State<AppState>,
    ApiQuery(q): ApiQuery<RangeQuery>,
) -> Result<Json<Vec<ProductPerformance>>, ApiError> {
    let mut tx = read_tx(&s.0.pool).await?;
    let rows = product_rows(&mut tx, q.period()?, None, 5, 0).await?;
    tx.commit().await.map_err(db)?;
    Ok(Json(rows))
}
pub async fn recent_sales(
    _: Authenticated,
    State(s): State<AppState>,
    ApiQuery(q): ApiQuery<RangeQuery>,
) -> Result<Json<Vec<super::sales::Sale>>, ApiError> {
    let p = q.period()?;
    Ok(Json(sqlx::query_as("SELECT * FROM hsi.sales WHERE created_at >= ($1::date::timestamp AT TIME ZONE 'Asia/Manila') AND created_at < ($2::date::timestamp AT TIME ZONE 'Asia/Manila') ORDER BY created_at DESC,id DESC LIMIT 5")
 .bind(p.from).bind(p.end()).fetch_all(&s.0.pool).await.map_err(db)?))
}
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Inventory {
    on_hand: i64,
    reserved: i64,
    available: i64,
    known_value: Decimal,
    unknown_products: i64,
    complete: bool,
}
pub async fn inventory(
    _: Authenticated,
    State(s): State<AppState>,
) -> Result<Json<Inventory>, ApiError> {
    Ok(Json(sqlx::query_as("SELECT coalesce(sum(stock),0)::bigint AS on_hand,coalesce(sum(reserved),0)::bigint AS reserved,coalesce(sum(stock-reserved),0)::bigint AS available,coalesce(sum(stock*average_cost),0) AS known_value,count(*) FILTER (WHERE stock>0 AND average_cost IS NULL) AS unknown_products, count(*) FILTER (WHERE stock>0 AND average_cost IS NULL)=0 AS complete FROM hsi.products")
 .fetch_one(&s.0.pool).await.map_err(db)?))
}
fn csv_text(s: &str) -> String {
    let trimmed = s.trim_start();
    let safe = if trimmed.starts_with(['=', '+', '-', '@']) || s.starts_with(['\t', '\r', '\n']) {
        format!("'{s}")
    } else {
        s.to_owned()
    };
    let quote = char::from(34);
    format!("{quote}{}{quote}", safe.replace(quote, "\"\""))
}
fn csv_response(name: &'static str, body: String) -> Result<Response, ApiError> {
    let disposition = HeaderValue::from_str(&format!("attachment; filename={name}"))
        .map_err(|_| ApiError::internal())?;
    Ok((
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/csv; charset=utf-8"),
            ),
            (header::CONTENT_DISPOSITION, disposition),
        ],
        body,
    )
        .into_response())
}
pub async fn financial_csv(
    _: Authenticated,
    State(s): State<AppState>,
    ApiQuery(q): ApiQuery<RangeQuery>,
) -> Result<Response, ApiError> {
    let p = q.period()?;
    let mut tx = read_tx(&s.0.pool).await?;
    let t = totals(&mut tx, p).await?;
    tx.commit().await.map_err(db)?;
    let body = format!(
        "From,Through,Revenue,COGS,Gross profit,Operating expenses,Net profit\r\n{},{},{:.2},{:.2},{:.2},{:.2},{:.2}\r\n",
        p.from, p.to, t.revenue, t.cogs, t.gross_profit, t.operating_expenses, t.net_profit
    );
    csv_response("hsi-financial.csv", body)
}
pub async fn products_csv(
    _: Authenticated,
    State(s): State<AppState>,
    ApiQuery(q): ApiQuery<RangeQuery>,
) -> Result<Response, ApiError> {
    let p = q.period()?;
    let mut tx = read_tx(&s.0.pool).await?;
    let rows = product_rows(&mut tx, p, q.sort.as_deref(), 10001, 0).await?;
    if rows.len() > 10000 {
        return Err(invalid());
    }
    tx.commit().await.map_err(db)?;
    let mut out = String::from("Product,Units,Revenue,COGS,Gross profit\r\n");
    for r in rows {
        out.push_str(&format!(
            "{},{},{:.2},{:.2},{:.2}\r\n",
            csv_text(&r.product_name),
            r.units,
            r.revenue,
            r.cogs,
            r.gross_profit
        ));
    }
    csv_response("hsi-product-performance.csv", out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profits_include_expenses_and_allow_losses() {
        assert_eq!(
            profits(Decimal::ZERO, Decimal::ZERO, Decimal::ZERO),
            (Decimal::ZERO, Decimal::ZERO)
        );
        assert_eq!(
            profits(Decimal::from(100), Decimal::from(80), Decimal::from(30)),
            (Decimal::from(20), Decimal::from(-10))
        );
    }
    #[test]
    fn validates_period_and_csv() {
        let d = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        assert_eq!(
            RangeQuery {
                from: Some(d),
                to: Some(d),
                ..Default::default()
            }
            .period()
            .unwrap()
            .end(),
            d + Duration::days(1)
        );
        assert!(
            RangeQuery {
                from: Some(d + Duration::days(1)),
                to: Some(d),
                ..Default::default()
            }
            .period()
            .is_err()
        );
        assert_eq!(csv_text(" =SUM(A1)"), "\"' =SUM(A1)\"");
        assert_eq!(csv_text("A\"B"), "\"A\"\"B\"");
    }
}
