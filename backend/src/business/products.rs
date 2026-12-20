use super::common::*;
use crate::{app::AppState, error::ApiError, middleware::authentication::Authenticated};
use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub volume_ml: i32,
    pub selling_price: Decimal,
    pub average_cost: Option<Decimal>,
    pub stock: i32,
    pub reserved: i32,
    pub image_key: Option<String>,
    pub archived_at: Option<DateTime<Utc>>,
    pub version: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProductInput {
    pub name: String,
    pub volume_ml: i32,
    pub selling_price: String,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateProduct {
    pub key: Uuid,
    pub product: ProductInput,
    pub initial_stock: i32,
    pub unit_cost: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateProduct {
    pub product: ProductInput,
    pub version: i64,
}
impl ProductInput {
    pub fn validate(&self) -> Result<(String, Decimal), ApiError> {
        let name = self.name.trim();
        if name.is_empty() || name.chars().count() > 160 || name.chars().any(char::is_control) {
            return Err(ApiError::field(
                "name",
                "Enter a name of up to 160 characters.",
            ));
        }
        if !(1..=100000).contains(&self.volume_ml) {
            return Err(ApiError::field(
                "volumeMl",
                "Enter a valid positive volume.",
            ));
        }
        let price = money(&self.selling_price).map_err(|_| {
            ApiError::field(
                "sellingPrice",
                "Enter a valid price with up to two decimals.",
            )
        })?;
        if price.is_zero() {
            return Err(ApiError::field("sellingPrice", "Price must be positive."));
        }
        Ok((name.to_owned(), price))
    }
}
pub async fn find(pool: &sqlx::PgPool, id: Uuid) -> Result<Product, ApiError> {
    sqlx::query_as("SELECT * FROM hsi.products WHERE id=$1")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(db)?
        .ok_or_else(missing)
}
pub async fn lock(tx: &mut Tx<'_>, id: Uuid) -> Result<Product, ApiError> {
    sqlx::query_as("SELECT * FROM hsi.products WHERE id=$1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(db)?
        .ok_or_else(missing)
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductPage {
    pub items: Vec<Product>,
    pub total: i64,
}
pub async fn list(
    _: Authenticated,
    State(s): State<AppState>,
    ApiQuery(q): ApiQuery<Page>,
) -> Result<Json<ProductPage>, ApiError> {
    let (limit, offset) = q.bounds()?;
    let status = q.status.as_deref().unwrap_or("active");
    let stock = q.stock.as_deref().unwrap_or("all");
    if !matches!(status, "active" | "archived" | "all")
        || !matches!(stock, "all" | "available" | "out")
    {
        return Err(ApiError::field(
            "initialStock",
            "Enter a valid opening quantity.",
        ));
    }
    let where_sql = " FROM hsi.products WHERE name ILIKE $1 AND ($2='all' OR ($2='active' AND archived_at IS NULL) OR ($2='archived' AND archived_at IS NOT NULL)) AND ($3='all' OR (archived_at IS NULL AND (($3='out' AND stock-reserved=0) OR ($3='available' AND stock-reserved>0))))";
    let pattern = q.pattern();
    let count: i64 = sqlx::query_scalar(&format!("SELECT count(*){where_sql}"))
        .bind(&pattern)
        .bind(status)
        .bind(stock)
        .fetch_one(&s.0.pool)
        .await
        .map_err(db)?;
    let items = sqlx::query_as(&format!(
        "SELECT *{where_sql} ORDER BY lower(name),id LIMIT $4 OFFSET $5"
    ))
    .bind(pattern)
    .bind(status)
    .bind(stock)
    .bind(limit)
    .bind(offset)
    .fetch_all(&s.0.pool)
    .await
    .map_err(db)?;
    Ok(Json(ProductPage {
        items,
        total: count,
    }))
}
pub async fn detail(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<Product>, ApiError> {
    Ok(Json(find(&s.0.pool, id).await?))
}
fn deletion_blocked(reserved: i32, protected: bool) -> bool {
    reserved != 0 || protected
}
pub async fn delete(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    // Sale and inventory operations take this same row lock. Foreign keys also
    // protect against dependent inserts from other transactions.
    let product = lock(&mut tx, id).await?;
    let protected: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM hsi.sale_items WHERE product_id=$1)
             OR EXISTS(SELECT 1 FROM hsi.stock_movements WHERE product_id=$1
                 AND (kind NOT IN ('opening','restock','adjustment_in','adjustment_out') OR sale_id IS NOT NULL))",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await
    .map_err(db)?;
    if product.reserved != 0 {
        return Err(ApiError::product_has_reservations());
    }
    if deletion_blocked(product.reserved, protected) {
        return Err(ApiError::product_has_history());
    }
    let has_guide: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM hsi.scent_guides WHERE product_id=$1)")
            .bind(id)
            .fetch_one(&mut *tx)
            .await
            .map_err(db)?;
    if has_guide {
        return Err(ApiError::product_has_guide());
    }
    // The restricted function preserves purchase totals, removes eligible
    // movements and queues the image within this same transaction.
    if let Err(error) = sqlx::query("SELECT hsi.delete_unused_product($1)")
        .bind(id)
        .execute(&mut *tx)
        .await
    {
        // Additional foreign keys may exist in a deployed schema.
        if error.as_database_error().and_then(|e| e.code()).as_deref() == Some("23503") {
            return Err(ApiError::product_has_history());
        }
        return Err(db(error));
    }
    tx.commit().await.map_err(db)?;
    Ok(Json(serde_json::json!({"ok": true})))
}
pub async fn create(
    _: Authenticated,
    State(s): State<AppState>,
    ApiJson(body): ApiJson<CreateProduct>,
) -> Result<Json<Product>, ApiError> {
    let (name, price) = body.product.validate()?;
    if !(0..=100000000).contains(&body.initial_stock) {
        return Err(ApiError::field("unitCost", "Enter the unit purchase cost."));
    }
    let cost = body
        .unit_cost
        .as_deref()
        .map(money)
        .transpose()
        .map_err(|_| ApiError::field("unitCost", "Enter a valid unit purchase cost."))?;
    if body.initial_stock > 0 && cost.is_none() {
        return Err(invalid());
    }
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    let id = Uuid::new_v4();
    let bytes = serde_json::to_vec(&body).map_err(|_| ApiError::internal())?;
    if let Some(existing) = claim(&mut tx, "product.create", body.key, &bytes, id).await? {
        tx.commit().await.map_err(db)?;
        return Ok(Json(find(&s.0.pool, existing).await?));
    }
    let average = if body.initial_stock > 0 { cost } else { None };
    sqlx::query("INSERT INTO hsi.products(id,name,volume_ml,selling_price,average_cost,stock) VALUES($1,$2,$3,$4,$5,$6)")
 .bind(id).bind(&name).bind(body.product.volume_ml).bind(price).bind(average).bind(body.initial_stock).execute(&mut *tx).await.map_err(db)?;
    if let Some(c) = average {
        movement(
            &mut tx,
            MovementInput {
                product: id,
                name: &name,
                kind: "opening",
                quantity: body.initial_stock,
                previous: 0,
                cost: c,
                reason: "Opening stock",
                notes: None,
                valuation: "purchase_cost",
                sale: None,
            },
        )
        .await?;
    }
    tx.commit().await.map_err(db)?;
    Ok(Json(find(&s.0.pool, id).await?))
}
pub async fn update(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<UpdateProduct>,
) -> Result<Json<Product>, ApiError> {
    let (name, price) = body.product.validate()?;
    let n=sqlx::query("UPDATE hsi.products SET name=$2,volume_ml=$3,selling_price=$4,version=version+1,updated_at=now() WHERE id=$1 AND version=$5 AND archived_at IS NULL")
 .bind(id).bind(name).bind(body.product.volume_ml).bind(price).bind(body.version).execute(&s.0.pool).await.map_err(db)?.rows_affected();
    if n == 0 {
        find(&s.0.pool, id).await?;
        return Err(conflict());
    }
    Ok(Json(find(&s.0.pool, id).await?))
}
async fn set_archive(s: AppState, id: Uuid, archive: bool) -> Result<Json<Product>, ApiError> {
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    let p = lock(&mut tx, id).await?;
    if archive && p.reserved > 0 {
        return Err(ApiError::product_has_reservations());
    }
    if (p.archived_at.is_some()) == archive {
        return Err(conflict());
    }
    sqlx::query("UPDATE hsi.products SET archived_at=CASE WHEN $2 THEN now() ELSE NULL END,version=version+1,updated_at=now() WHERE id=$1")
 .bind(id).bind(archive).execute(&mut *tx).await.map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(Json(find(&s.0.pool, id).await?))
}
pub async fn archive(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<Product>, ApiError> {
    set_archive(s, id, true).await
}
pub async fn restore(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<Product>, ApiError> {
    set_archive(s, id, false).await
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deletion_requires_no_stock_reservations_or_references() {
        assert!(!deletion_blocked(0, false));
        assert!(deletion_blocked(1, false));
        assert!(deletion_blocked(0, true));
    }
    #[test]
    fn accepts_create_and_edit_without_threshold() {
        let product = serde_json::json!({"name":"Rose","volumeMl":50,"sellingPrice":"100"});
        let create: CreateProduct = serde_json::from_value(serde_json::json!({
            "key": Uuid::nil(), "product": product, "initialStock": 0, "unitCost": null
        }))
        .unwrap();
        assert!(create.product.validate().is_ok());
        let update: UpdateProduct = serde_json::from_value(serde_json::json!({
            "product": product, "version": 1
        }))
        .unwrap();
        assert!(update.product.validate().is_ok());
        assert!(
            serde_json::to_value(create).unwrap()["product"]
                .get("lowThreshold")
                .is_none()
        );
    }
    #[test]
    fn validates_product() {
        let mut p = ProductInput {
            name: "  Test  ".into(),
            volume_ml: 50,
            selling_price: "100.00".into(),
        };
        assert_eq!(p.validate().unwrap().0, "Test");
        p.selling_price = "0".into();
        assert!(p.validate().is_err());
        p.selling_price = "1".into();
        p.volume_ml = 0;
        assert!(p.validate().is_err());
    }
}
