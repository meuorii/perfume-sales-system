use super::{common::*, products, storage};
use crate::{app::AppState, error::ApiError, middleware::authentication::Authenticated};
use axum::{Json, extract::State, response::Response};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::types::Json as SqlJson;
use std::collections::HashSet;
use uuid::Uuid;

pub mod import;

const OCCASIONS: [&str; 4] = ["everyday", "date-night", "formal-events", "evening"];
const PUBLIC_FROM: &str = " FROM hsi.scent_guides g JOIN hsi.products p ON p.id=g.product_id
 WHERE g.status='published' AND p.archived_at IS NULL";
const PUBLIC_COLUMNS: &str = "SELECT g.slug,p.name,p.volume_ml,p.selling_price,g.short_description,
 g.description,g.scent_profile,g.weather_rating,g.is_featured,
 CASE WHEN p.stock-p.reserved>0 THEN 'available' ELSE 'out_of_stock' END availability,
 CASE WHEN p.image_key IS NOT NULL THEN '/api/v1/public/scents/'||g.slug||'/image' END image_url,
 (SELECT messenger_url FROM hsi.business_settings WHERE singleton) inquiry_url,
 COALESCE((SELECT jsonb_agg(n.note_name ORDER BY n.sort_order,n.id) FROM hsi.scent_guide_notes n WHERE n.guide_id=g.id),'[]'::jsonb) main_notes,
 COALESCE((SELECT jsonb_agg(o.slug ORDER BY o.sort_order) FROM hsi.scent_guide_occasions a JOIN hsi.scent_occasions o ON o.id=a.occasion_id WHERE a.guide_id=g.id),'[]'::jsonb) best_for";

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PublicScent {
    slug: String,
    name: String,
    volume_ml: i32,
    selling_price: Decimal,
    short_description: String,
    description: String,
    scent_profile: String,
    weather_rating: i16,
    is_featured: bool,
    availability: String,
    image_url: Option<String>,
    inquiry_url: Option<String>,
    main_notes: SqlJson<Vec<String>>,
    best_for: SqlJson<Vec<String>>,
}
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PublicQuery {
    search: Option<String>,
    best_for: Option<String>,
    availability: Option<String>,
    sort: Option<String>,
    featured: Option<bool>,
    page: Option<i64>,
    limit: Option<i64>,
}
impl PublicQuery {
    fn validate(&self) -> Result<(i64, i64, &str), ApiError> {
        let page = self.page.unwrap_or(1);
        let limit = self.limit.unwrap_or(20);
        let sort = self.sort.as_deref().unwrap_or("name");
        if !(1..=100000).contains(&page)
            || !(1..=50).contains(&limit)
            || self
                .search
                .as_ref()
                .is_some_and(|s| s.chars().count() > 100 || s.chars().any(char::is_control))
            || self
                .best_for
                .as_deref()
                .is_some_and(|s| !OCCASIONS.contains(&s))
            || self
                .availability
                .as_deref()
                .is_some_and(|s| !matches!(s, "available" | "out_of_stock" | "all"))
            || !matches!(sort, "name" | "price_asc" | "price_desc")
        {
            return Err(invalid());
        }
        Ok((limit, (page - 1) * limit, sort))
    }
}
fn pattern(s: Option<&str>) -> String {
    format!(
        "%{}%",
        s.unwrap_or("")
            .trim()
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    )
}
const FILTER: &str = " AND p.name ILIKE $1 AND ($2::text IS NULL OR EXISTS
 (SELECT 1 FROM hsi.scent_guide_occasions a JOIN hsi.scent_occasions o ON o.id=a.occasion_id WHERE a.guide_id=g.id AND o.slug=$2))
 AND ($3::text IS NULL OR $3='all' OR ($3='available' AND p.stock>p.reserved) OR ($3='out_of_stock' AND p.stock=p.reserved))
 AND ($4::bool IS NULL OR g.is_featured=$4)";

pub async fn public_list(
    State(s): State<AppState>,
    ApiQuery(q): ApiQuery<PublicQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (limit, offset, sort) = q.validate()?;
    let order = match sort {
        "name" if q.featured == Some(true) && q.sort.is_none() => "g.sort_order,lower(p.name),g.id",
        "price_asc" => "p.selling_price,p.name,g.id",
        "price_desc" => "p.selling_price DESC,p.name,g.id",
        _ => "lower(p.name),g.id",
    };
    let pat = pattern(q.search.as_deref());
    let count: i64 = sqlx::query_scalar(&format!("SELECT count(*){PUBLIC_FROM}{FILTER}"))
        .bind(&pat)
        .bind(&q.best_for)
        .bind(&q.availability)
        .bind(q.featured)
        .fetch_one(&s.0.pool)
        .await
        .map_err(db)?;
    let items: Vec<PublicScent> = sqlx::query_as(&format!(
        "{PUBLIC_COLUMNS}{PUBLIC_FROM}{FILTER} ORDER BY {order} LIMIT $5 OFFSET $6"
    ))
    .bind(pat)
    .bind(q.best_for)
    .bind(q.availability)
    .bind(q.featured)
    .bind(limit)
    .bind(offset)
    .fetch_all(&s.0.pool)
    .await
    .map_err(db)?;
    Ok(Json(serde_json::json!({"items":items,"total":count})))
}
pub async fn public_info(State(s): State<AppState>) -> Result<Json<serde_json::Value>, ApiError> {
    let url: Option<String> =
        sqlx::query_scalar("SELECT messenger_url FROM hsi.business_settings WHERE singleton")
            .fetch_one(&s.0.pool)
            .await
            .map_err(db)?;
    Ok(Json(serde_json::json!({"inquiryUrl":url})))
}
fn valid_slug(s: &str) -> bool {
    (1..=100).contains(&s.len())
        && s.split('-').all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}
pub async fn public_detail(
    State(s): State<AppState>,
    ApiPath(slug): ApiPath<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if !valid_slug(&slug) {
        return Err(missing());
    }
    let scent: PublicScent =
        sqlx::query_as(&format!("{PUBLIC_COLUMNS}{PUBLIC_FROM} AND g.slug=$1"))
            .bind(&slug)
            .fetch_optional(&s.0.pool)
            .await
            .map_err(db)?
            .ok_or_else(missing)?;
    let related:Vec<PublicScent>=sqlx::query_as(&format!("{PUBLIC_COLUMNS}{PUBLIC_FROM}
      AND g.id IN (SELECT r.related_guide_id FROM hsi.scent_guide_related r JOIN hsi.scent_guides src ON src.id=r.guide_id WHERE src.slug=$1)
      ORDER BY (SELECT r.sort_order FROM hsi.scent_guide_related r JOIN hsi.scent_guides src ON src.id=r.guide_id WHERE src.slug=$1 AND r.related_guide_id=g.id),g.id LIMIT 20"))
      .bind(slug).fetch_all(&s.0.pool).await.map_err(db)?;
    Ok(Json(
        serde_json::json!({"scent":scent,"relatedScents":related}),
    ))
}
pub async fn public_image(
    State(s): State<AppState>,
    ApiPath(slug): ApiPath<String>,
) -> Result<Response, ApiError> {
    if !valid_slug(&slug) {
        return Err(missing());
    }
    let key: Option<String> = sqlx::query_scalar(&format!(
        "SELECT p.image_key{PUBLIC_FROM} AND g.slug=$1 AND p.image_key IS NOT NULL"
    ))
    .bind(slug)
    .fetch_optional(&s.0.pool)
    .await
    .map_err(db)?;
    let key = key.filter(|k| storage::valid_key(k)).ok_or_else(missing)?;
    storage::read_image(
        s.0.storage.as_ref().ok_or_else(ApiError::unavailable)?,
        &key,
    )
    .await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GuideInput {
    pub product_id: Uuid,
    pub slug: String,
    pub short_description: String,
    pub description: String,
    pub scent_profile: String,
    pub weather_rating: Option<i16>,
    pub main_notes: Vec<String>,
    pub best_for: Vec<String>,
    pub related_ids: Vec<Uuid>,
    pub is_featured: bool,
    pub sort_order: i32,
    pub version: Option<i64>,
}
fn clean_input(mut v: GuideInput) -> Result<GuideInput, ApiError> {
    v.slug = v.slug.trim().to_ascii_lowercase();
    if !valid_slug(&v.slug) {
        return Err(ApiError::field(
            "slug",
            "Use lowercase letters, numbers and single hyphens.",
        ));
    }
    for (value, max, field) in [
        (&mut v.short_description, 240, "shortDescription"),
        (&mut v.scent_profile, 160, "scentProfile"),
    ] {
        *value = value.split_whitespace().collect::<Vec<_>>().join(" ");
        if value.chars().count() > max || value.chars().any(char::is_control) {
            return Err(ApiError::field(field, "Text is too long or invalid."));
        }
    }
    v.description = v
        .description
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned();
    if v.description.chars().count() > 5000
        || v.description.chars().any(|c| c != '\n' && c.is_control())
    {
        return Err(ApiError::field(
            "description",
            "Text is too long or invalid.",
        ));
    }
    if v.weather_rating.is_some_and(|n| !(1..=5).contains(&n)) {
        return Err(ApiError::field(
            "weatherRating",
            "Choose a rating from 1 to 5.",
        ));
    }
    if !(0..=100000).contains(&v.sort_order) {
        return Err(ApiError::field(
            "sortOrder",
            "Enter an order from 0 to 100000.",
        ));
    }
    if v.main_notes.len() > 12 {
        return Err(ApiError::field("mainNotes", "Use up to 12 notes."));
    }
    let mut seen = HashSet::new();
    for note in &mut v.main_notes {
        *note = note.split_whitespace().collect::<Vec<_>>().join(" ");
        if note.is_empty()
            || note.chars().count() > 80
            || note.chars().any(char::is_control)
            || !seen.insert(note.to_lowercase())
        {
            return Err(ApiError::field(
                "mainNotes",
                "Enter unique notes of up to 80 characters.",
            ));
        }
    }
    let mut occasions = HashSet::new();
    if v.best_for
        .iter()
        .any(|x| !OCCASIONS.contains(&x.as_str()) || !occasions.insert(x.clone()))
    {
        return Err(ApiError::field(
            "bestFor",
            "Choose valid, distinct occasions.",
        ));
    }
    let mut related = HashSet::new();
    if v.related_ids.len() > 20 || v.related_ids.iter().any(|id| !related.insert(*id)) {
        return Err(ApiError::field(
            "relatedIds",
            "Choose up to 20 distinct guides.",
        ));
    }
    Ok(v)
}
fn publish_ready(v: &GuideInput, active: bool, image: bool) -> Result<(), ApiError> {
    if !active {
        return Err(ApiError::field("productId", "Select an active product."));
    }
    if !image {
        return Err(ApiError::field(
            "productId",
            "Add a product image before publishing.",
        ));
    }
    for (valid, field) in [
        (!v.short_description.is_empty(), "shortDescription"),
        (!v.description.is_empty(), "description"),
        (!v.scent_profile.is_empty(), "scentProfile"),
        (!v.main_notes.is_empty(), "mainNotes"),
        (!v.best_for.is_empty(), "bestFor"),
        (v.weather_rating.is_some(), "weatherRating"),
    ] {
        if !valid {
            return Err(ApiError::field(
                field,
                "Complete this field before publishing.",
            ));
        }
    }
    Ok(())
}
fn write_error(e: sqlx::Error) -> ApiError {
    if let Some(d) = e.as_database_error()
        && d.code().as_deref() == Some("23505")
    {
        return match d.constraint() {
            Some("scent_guides_slug_key") => {
                ApiError::field("slug", "This public slug is already used.")
            }
            _ => ApiError::field("productId", "This product already has a guide."),
        };
    }
    db(e)
}
async fn product_state(tx: &mut Tx<'_>, id: Uuid) -> Result<(bool, bool), ApiError> {
    let p = products::lock(tx, id).await?;
    Ok((
        p.archived_at.is_none(),
        p.image_key.as_ref().is_some_and(|k| storage::valid_key(k)),
    ))
}
async fn relations(tx: &mut Tx<'_>, id: Uuid, v: &GuideInput) -> Result<(), ApiError> {
    if v.related_ids.contains(&id) {
        return Err(ApiError::field(
            "relatedIds",
            "A guide cannot recommend itself.",
        ));
    }
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM hsi.scent_guides WHERE id=ANY($1)")
        .bind(&v.related_ids)
        .fetch_one(&mut **tx)
        .await
        .map_err(db)?;
    if count != v.related_ids.len() as i64 {
        return Err(ApiError::field(
            "relatedIds",
            "A selected guide no longer exists.",
        ));
    }
    for table in [
        "scent_guide_notes",
        "scent_guide_occasions",
        "scent_guide_related",
    ] {
        sqlx::query(&format!("DELETE FROM hsi.{table} WHERE guide_id=$1"))
            .bind(id)
            .execute(&mut **tx)
            .await
            .map_err(db)?;
    }
    for (i, note) in v.main_notes.iter().enumerate() {
        sqlx::query("INSERT INTO hsi.scent_guide_notes(id,guide_id,note_name,sort_order) VALUES($1,$2,$3,$4)")
          .bind(Uuid::new_v4()).bind(id).bind(note).bind(i as i32).execute(&mut **tx).await.map_err(db)?;
    }
    for occasion in &v.best_for {
        sqlx::query("INSERT INTO hsi.scent_guide_occasions(guide_id,occasion_id) SELECT $1,id FROM hsi.scent_occasions WHERE slug=$2")
          .bind(id).bind(occasion).execute(&mut **tx).await.map_err(db)?;
    }
    for (i, other) in v.related_ids.iter().enumerate() {
        sqlx::query("INSERT INTO hsi.scent_guide_related(guide_id,related_guide_id,sort_order) VALUES($1,$2,$3)")
          .bind(id).bind(other).bind(i as i32).execute(&mut **tx).await.map_err(db)?;
    }
    Ok(())
}

const ADMIN_SELECT: &str = "SELECT g.id,g.product_id,p.name product_name,p.volume_ml,
 (p.image_key IS NOT NULL) has_image,(p.archived_at IS NULL) product_active,
 g.slug,coalesce(g.short_description,'') short_description,coalesce(g.description,'') description,
 coalesce(g.scent_profile,'') scent_profile,g.weather_rating,g.status,g.is_featured,g.sort_order,g.version,
 coalesce((SELECT jsonb_agg(n.note_name ORDER BY n.sort_order,n.id) FROM hsi.scent_guide_notes n WHERE n.guide_id=g.id),'[]'::jsonb) main_notes,
 coalesce((SELECT jsonb_agg(o.slug ORDER BY o.sort_order) FROM hsi.scent_guide_occasions a JOIN hsi.scent_occasions o ON o.id=a.occasion_id WHERE a.guide_id=g.id),'[]'::jsonb) best_for,
 coalesce((SELECT jsonb_agg(r.related_guide_id ORDER BY r.sort_order) FROM hsi.scent_guide_related r WHERE r.guide_id=g.id),'[]'::jsonb) related_ids,
 coalesce((SELECT jsonb_agg(p2.name ORDER BY r.sort_order) FROM hsi.scent_guide_related r
 JOIN hsi.scent_guides g2 ON g2.id=r.related_guide_id JOIN hsi.products p2 ON p2.id=g2.product_id
 WHERE r.guide_id=g.id),'[]'::jsonb) related_names
 FROM hsi.scent_guides g JOIN hsi.products p ON p.id=g.product_id";
#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Guide {
    pub id: Uuid,
    product_id: Uuid,
    product_name: String,
    volume_ml: i32,
    has_image: bool,
    product_active: bool,
    pub slug: String,
    short_description: String,
    description: String,
    scent_profile: String,
    weather_rating: Option<i16>,
    pub status: String,
    is_featured: bool,
    sort_order: i32,
    pub version: i64,
    main_notes: SqlJson<Vec<String>>,
    best_for: SqlJson<Vec<String>>,
    related_ids: SqlJson<Vec<Uuid>>,
    related_names: SqlJson<Vec<String>>,
}
impl Guide {
    fn input(&self) -> GuideInput {
        GuideInput {
            product_id: self.product_id,
            slug: self.slug.clone(),
            short_description: self.short_description.clone(),
            description: self.description.clone(),
            scent_profile: self.scent_profile.clone(),
            weather_rating: self.weather_rating,
            main_notes: self.main_notes.0.clone(),
            best_for: self.best_for.0.clone(),
            related_ids: self.related_ids.0.clone(),
            is_featured: self.is_featured,
            sort_order: self.sort_order,
            version: Some(self.version),
        }
    }
}
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdminQuery {
    search: Option<String>,
    status: Option<String>,
    best_for: Option<String>,
    page: Option<i64>,
    limit: Option<i64>,
}
pub async fn list(
    _: Authenticated,
    State(s): State<AppState>,
    ApiQuery(q): ApiQuery<AdminQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let (limit, offset, _) = PublicQuery {
        search: q.search.clone(),
        best_for: q.best_for.clone(),
        page: q.page,
        limit: q.limit,
        ..Default::default()
    }
    .validate()?;
    if q.status
        .as_deref()
        .is_some_and(|s| !matches!(s, "draft" | "published"))
    {
        return Err(invalid());
    }
    let filter=" WHERE p.name ILIKE $1 AND ($2::text IS NULL OR g.status=$2)
      AND ($3::text IS NULL OR EXISTS(SELECT 1 FROM hsi.scent_guide_occasions a JOIN hsi.scent_occasions o ON o.id=a.occasion_id WHERE a.guide_id=g.id AND o.slug=$3))";
    let pat = pattern(q.search.as_deref());
    let items: Vec<Guide> = sqlx::query_as(&format!(
        "{ADMIN_SELECT}{filter} ORDER BY g.sort_order,lower(p.name),g.id LIMIT $4 OFFSET $5"
    ))
    .bind(&pat)
    .bind(&q.status)
    .bind(&q.best_for)
    .bind(limit)
    .bind(offset)
    .fetch_all(&s.0.pool)
    .await
    .map_err(db)?;
    let total: i64 = sqlx::query_scalar(&format!(
        "SELECT count(*) FROM hsi.scent_guides g JOIN hsi.products p ON p.id=g.product_id{filter}"
    ))
    .bind(pat)
    .bind(q.status)
    .bind(q.best_for)
    .fetch_one(&s.0.pool)
    .await
    .map_err(db)?;
    let counts:(i64,i64,i64)=sqlx::query_as("SELECT count(*) FILTER(WHERE status='published'),count(*) FILTER(WHERE status='draft'),count(*) FILTER(WHERE is_featured) FROM hsi.scent_guides")
      .fetch_one(&s.0.pool).await.map_err(db)?;
    Ok(Json(
        serde_json::json!({"items":items,"total":total,"counts":{"published":counts.0,"draft":counts.1,"featured":counts.2}}),
    ))
}
async fn find(pool: &sqlx::PgPool, id: Uuid) -> Result<Guide, ApiError> {
    sqlx::query_as(&format!("{ADMIN_SELECT} WHERE g.id=$1"))
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(db)?
        .ok_or_else(missing)
}
pub async fn detail(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<Guide>, ApiError> {
    Ok(Json(find(&s.0.pool, id).await?))
}
async fn locked(tx: &mut Tx<'_>, id: Uuid) -> Result<Guide, ApiError> {
    // Lock the parent before reading its children or changing its version.
    let exists: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM hsi.scent_guides WHERE id=$1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(db)?;
    if exists.is_none() {
        return Err(missing());
    }
    sqlx::query_as(&format!("{ADMIN_SELECT} WHERE g.id=$1"))
        .bind(id)
        .fetch_one(&mut **tx)
        .await
        .map_err(db)
}
pub async fn create(
    _: Authenticated,
    State(s): State<AppState>,
    ApiJson(v): ApiJson<GuideInput>,
) -> Result<Json<Guide>, ApiError> {
    let v = clean_input(v)?;
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    product_state(&mut tx, v.product_id).await?;
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO hsi.scent_guides(id,product_id,slug,short_description,description,scent_profile,weather_rating,is_featured,sort_order)
      VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9)").bind(id).bind(v.product_id).bind(&v.slug).bind(&v.short_description)
      .bind(&v.description).bind(&v.scent_profile).bind(v.weather_rating).bind(v.is_featured).bind(v.sort_order)
      .execute(&mut *tx).await.map_err(write_error)?;
    relations(&mut tx, id, &v).await?;
    tx.commit().await.map_err(db)?;
    Ok(Json(find(&s.0.pool, id).await?))
}
pub async fn update(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(v): ApiJson<GuideInput>,
) -> Result<Json<Guide>, ApiError> {
    let v = clean_input(v)?;
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    let old = locked(&mut tx, id).await?;
    if Some(old.version) != v.version || old.product_id != v.product_id {
        return Err(conflict());
    }
    let (active, image) = product_state(&mut tx, v.product_id).await?;
    if old.status == "published" {
        publish_ready(&v, active, image)?;
    }
    sqlx::query("UPDATE hsi.scent_guides SET slug=$2,short_description=$3,description=$4,scent_profile=$5,
      weather_rating=$6,is_featured=$7,sort_order=$8,version=version+1,updated_at=now() WHERE id=$1")
      .bind(id).bind(&v.slug).bind(&v.short_description).bind(&v.description).bind(&v.scent_profile)
      .bind(v.weather_rating).bind(v.is_featured).bind(v.sort_order).execute(&mut *tx).await.map_err(write_error)?;
    relations(&mut tx, id, &v).await?;
    tx.commit().await.map_err(db)?;
    Ok(Json(find(&s.0.pool, id).await?))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Version {
    pub version: i64,
}
async fn transition(
    s: AppState,
    id: Uuid,
    v: Version,
    publish: bool,
) -> Result<Json<Guide>, ApiError> {
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    let old = locked(&mut tx, id).await?;
    if old.version != v.version {
        return Err(conflict());
    }
    if publish {
        if old.status != "draft" {
            return Err(conflict());
        }
        let (active, image) = product_state(&mut tx, old.product_id).await?;
        publish_ready(&old.input(), active, image)?;
    } else if old.status != "published" {
        return Err(conflict());
    }
    sqlx::query("UPDATE hsi.scent_guides SET status=$2,published_at=CASE WHEN $2='published' THEN now() ELSE NULL END,
      version=version+1,updated_at=now() WHERE id=$1")
      .bind(id).bind(if publish {"published"} else {"draft"}).execute(&mut *tx).await.map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(Json(find(&s.0.pool, id).await?))
}
pub async fn publish(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(v): ApiJson<Version>,
) -> Result<Json<Guide>, ApiError> {
    transition(s, id, v, true).await
}
pub async fn unpublish(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(v): ApiJson<Version>,
) -> Result<Json<Guide>, ApiError> {
    transition(s, id, v, false).await
}
pub async fn delete(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(v): ApiJson<Version>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    let old = locked(&mut tx, id).await?;
    if old.version != v.version {
        return Err(conflict());
    }
    sqlx::query("DELETE FROM hsi.scent_guides WHERE id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
    tx.commit().await.map_err(db)?;
    Ok(Json(serde_json::json!({"ok":true})))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> GuideInput {
        GuideInput {
            product_id: Uuid::nil(),
            slug: "  Y-EDP ".into(),
            short_description: " Fresh  scent ".into(),
            description: "Description".into(),
            scent_profile: "Fresh".into(),
            weather_rating: Some(3),
            main_notes: vec!["Apple".into()],
            best_for: vec!["everyday".into()],
            related_ids: vec![],
            is_featured: false,
            sort_order: 0,
            version: None,
        }
    }
    #[test]
    fn validation_and_publication() {
        let v = clean_input(input()).unwrap();
        assert_eq!(v.slug, "y-edp");
        assert_eq!(v.short_description, "Fresh scent");
        let mut paragraphs = input();
        paragraphs.description = "First paragraph.\n\nSecond paragraph.".into();
        assert_eq!(
            clean_input(paragraphs).unwrap().description,
            "First paragraph.\n\nSecond paragraph."
        );
        assert!(publish_ready(&v, true, true).is_ok());
        assert!(publish_ready(&v, false, true).is_err());
        assert!(publish_ready(&v, true, false).is_err());
        let mut v = input();
        v.main_notes.push(" apple ".into());
        assert!(clean_input(v).is_err());
        let mut v = input();
        v.weather_rating = Some(6);
        assert!(clean_input(v).is_err());
        let mut v = input();
        v.best_for.push("woody".into());
        assert!(clean_input(v).is_err());
        let mut v = input();
        v.slug = "../bad".into();
        assert!(clean_input(v).is_err());
        let mut v = input();
        v.description.clear();
        assert!(publish_ready(&v, true, true).is_err());
    }
    #[test]
    fn public_query_bounds_and_patterns() {
        assert!(
            PublicQuery {
                limit: Some(51),
                ..Default::default()
            }
            .validate()
            .is_err()
        );
        assert!(
            PublicQuery {
                sort: Some("injection".into()),
                ..Default::default()
            }
            .validate()
            .is_err()
        );
        assert!(
            PublicQuery {
                best_for: Some("family".into()),
                ..Default::default()
            }
            .validate()
            .is_err()
        );
        assert_eq!(pattern(Some("a%b_c")), "%a\\%b\\_c%");
        assert!(valid_slug("y-edp"));
        assert!(!valid_slug("a--b"));
    }
    #[test]
    fn public_projection_contains_only_customer_fields() {
        let scent = PublicScent {
            slug: "test".into(),
            name: "Test".into(),
            volume_ml: 50,
            selling_price: Decimal::new(32000, 2),
            short_description: "Short".into(),
            description: "Full".into(),
            scent_profile: "Fresh".into(),
            weather_rating: 3,
            is_featured: true,
            availability: "available".into(),
            image_url: Some("/api/v1/public/scents/test/image".into()),
            inquiry_url: None,
            main_notes: SqlJson(vec!["Apple".into()]),
            best_for: SqlJson(vec!["everyday".into()]),
        };
        let json = serde_json::to_value(scent).unwrap();
        for private in [
            "averageCost",
            "stock",
            "reserved",
            "imageKey",
            "productId",
            "id",
            "version",
        ] {
            assert!(json.get(private).is_none());
        }
        assert_eq!(json["sellingPrice"], "320.00");
        assert_eq!(json["availability"], "available");
    }
}
