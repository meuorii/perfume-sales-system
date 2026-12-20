use super::{GuideInput, clean_input, publish_ready, valid_slug};
use crate::{
    app::AppState,
    business::common::{ApiJson, ClaimError, claim_checked, conflict},
    error::ApiError,
    middleware::authentication::Authenticated,
};
use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};
use sqlx::{Acquire, PgConnection, Postgres, QueryBuilder};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    future::Future,
    time::Instant,
};
use uuid::Uuid;

const MAX_GUIDES: usize = 100;

fn database_error(stage: &'static str, error: sqlx::Error) -> ApiError {
    let state = error
        .as_database_error()
        .and_then(|e| e.code())
        .filter(|s| s.len() == 5 && s.bytes().all(|b| b.is_ascii_alphanumeric()))
        .map(|s| s.into_owned());
    let (category, response) = match state.as_deref() {
        Some("23505" | "23503" | "40001" | "40P01" | "55P03") => ("conflict", conflict()),
        Some("23514") => ("constraint", ApiError::validation()),
        Some("57014" | "53300" | "57P01" | "57P02" | "57P03") => {
            ("availability", ApiError::unavailable())
        }
        Some(s) if s.starts_with("08") => ("connection", ApiError::unavailable()),
        Some("42501") => ("privilege", ApiError::internal()),
        Some("42P01" | "42703") => ("schema", ApiError::internal()),
        _ if matches!(
            error,
            sqlx::Error::PoolTimedOut
                | sqlx::Error::PoolClosed
                | sqlx::Error::Io(_)
                | sqlx::Error::Tls(_)
        ) =>
        {
            ("connection", ApiError::unavailable())
        }
        _ => ("unexpected", ApiError::internal()),
    };
    tracing::warn!(
        operation = "scent-guide.import",
        stage,
        category,
        sqlstate = state.as_deref().unwrap_or("none"),
        "import database operation failed"
    );
    response
}

async fn sql_stage<T>(
    stage: &'static str,
    future: impl Future<Output = Result<T, sqlx::Error>>,
) -> Result<T, ApiError> {
    let start = Instant::now();
    tracing::info!(
        operation = "scent-guide.import",
        stage,
        "import stage started"
    );
    let result = future.await.map_err(|e| database_error(stage, e));
    tracing::info!(
        operation = "scent-guide.import",
        stage,
        elapsed_ms = start.elapsed().as_millis(),
        success = result.is_ok(),
        "import stage finished"
    );
    result
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Document {
    schema_version: u32,
    guides: Vec<ImportGuide>,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImportGuide {
    product_name: String,
    slug: String,
    short_description: String,
    description: String,
    scent_profile: String,
    main_notes: Vec<String>,
    best_for: Vec<String>,
    weather_rating: i16,
    related_slugs: Vec<String>,
    is_featured: bool,
    sort_order: i32,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PreviewRequest {
    document: Document,
    mappings: BTreeMap<usize, Uuid>,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommitRequest {
    document: Document,
    mappings: BTreeMap<usize, Uuid>,
    selected: Vec<usize>,
    key: Uuid,
}
#[derive(Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    id: Uuid,
    name: String,
    volume_ml: i32,
    selling_price: String,
    has_image: bool,
    active: bool,
}
#[derive(Clone, sqlx::FromRow)]
struct Existing {
    id: Uuid,
    product_id: Uuid,
    slug: String,
    status: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    index: usize,
    guide: ImportGuide,
    status: &'static str,
    matched_product: Option<Candidate>,
    candidates: Vec<Candidate>,
    existing_slug: Option<String>,
    messages: Vec<String>,
    warnings: Vec<String>,
}
#[derive(Serialize, Default)]
pub struct Summary {
    total: usize,
    ready: usize,
    existing: usize,
    unmatched: usize,
    invalid: usize,
    conflicts: usize,
}
#[derive(Serialize)]
pub struct Preview {
    summary: Summary,
    items: Vec<Item>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitResult {
    created: Vec<String>,
    skipped: Vec<String>,
    warnings: Vec<String>,
    already_processed: bool,
}

fn normalized_name(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}
fn guide_input(g: &ImportGuide, product_id: Uuid, related_ids: Vec<Uuid>) -> GuideInput {
    GuideInput {
        product_id,
        slug: g.slug.clone(),
        short_description: g.short_description.clone(),
        description: g.description.clone(),
        scent_profile: g.scent_profile.clone(),
        weather_rating: Some(g.weather_rating),
        main_notes: g.main_notes.clone(),
        best_for: g.best_for.clone(),
        related_ids,
        is_featured: g.is_featured,
        sort_order: g.sort_order,
        version: None,
    }
}
fn validate_guide(g: &ImportGuide) -> Result<(), String> {
    if normalized_name(&g.product_name).is_empty()
        || g.product_name.chars().count() > 160
        || g.product_name.chars().any(char::is_control)
    {
        return Err("Enter a valid product name.".into());
    }
    if !valid_slug(&g.slug) {
        return Err("Use a lowercase URL slug with single hyphens.".into());
    }
    let input = clean_input(guide_input(g, Uuid::nil(), vec![])).map_err(|_| {
        "Check description lengths, notes, occasions, weather rating and display order.".to_owned()
    })?;
    publish_ready(&input, true, true)
        .map_err(|_| "Complete all required guide fields.".to_owned())?;
    let mut seen = HashSet::new();
    if g.related_slugs.len() > 20
        || g.related_slugs
            .iter()
            .any(|s| !valid_slug(s) || s == &g.slug || !seen.insert(s))
    {
        return Err("Related slugs must be valid, distinct, and different from this slug.".into());
    }
    Ok(())
}
fn document_valid(doc: &Document, mappings: &BTreeMap<usize, Uuid>) -> Result<(), ApiError> {
    if doc.schema_version != 1
        || doc.guides.is_empty()
        || doc.guides.len() > MAX_GUIDES
        || mappings.keys().any(|i| *i >= doc.guides.len())
    {
        return Err(ApiError::invalid());
    }
    Ok(())
}
fn selection_valid(r: &CommitRequest) -> bool {
    let selected: HashSet<_> = r.selected.iter().copied().collect();
    !selected.is_empty()
        && selected.len() == r.selected.len()
        && selected
            .iter()
            .all(|i| *i < r.document.guides.len() && r.mappings.contains_key(i))
}
fn resolve_related(g: &ImportGuide, resolved: &HashMap<String, Uuid>) -> (Vec<Uuid>, Vec<String>) {
    let mut links = Vec::new();
    let mut warnings = Vec::new();
    for slug in &g.related_slugs {
        if let Some(other) = resolved.get(slug) {
            links.push(*other);
        } else {
            warnings.push(format!("{}: related scent '{slug}' was skipped.", g.slug));
        }
    }
    (links, warnings)
}
fn analyze(
    doc: &Document,
    mappings: &BTreeMap<usize, Uuid>,
    products: &[Candidate],
    existing: &[Existing],
) -> Preview {
    let mut items: Vec<Item> = doc
        .guides
        .iter()
        .enumerate()
        .map(|(index, g)| {
            let candidates: Vec<_> = products
                .iter()
                .filter(|p| {
                    p.active && normalized_name(&p.name) == normalized_name(&g.product_name)
                })
                .take(20)
                .cloned()
                .collect();
            let matched = if let Some(id) = mappings.get(&index) {
                products.iter().find(|p| p.id == *id && p.active).cloned()
            } else if candidates.len() == 1 {
                Some(candidates[0].clone())
            } else {
                None
            };
            let mut item = Item {
                index,
                guide: g.clone(),
                status: "ready",
                matched_product: matched,
                candidates,
                existing_slug: None,
                messages: vec![],
                warnings: vec![],
            };
            if let Err(message) = validate_guide(g) {
                item.status = "invalid";
                item.messages.push(message);
                return item;
            }
            if item.matched_product.is_none() {
                item.status = if !mappings.contains_key(&index) && item.candidates.len() > 1 {
                    "ambiguous_product"
                } else {
                    "unmatched_product"
                };
                item.messages
                    .push("Select an active inventory product.".into());
                return item;
            }
            let p = item.matched_product.as_ref().unwrap();
            if let Some(other) = existing
                .iter()
                .find(|e| e.slug == g.slug && e.product_id != p.id)
            {
                item.status = "conflict";
                item.existing_slug = Some(other.slug.clone());
                item.messages
                    .push("This slug belongs to another product.".into());
            } else if let Some(guide) = existing.iter().find(|e| e.product_id == p.id) {
                item.status = "existing";
                item.existing_slug = Some(guide.slug.clone());
                item.messages.push(format!(
                    "Existing {} guide will be preserved.",
                    guide.status
                ));
            }
            if !p.has_image {
                item.warnings
                    .push("Add a product image before publishing.".into());
            }
            item
        })
        .collect();
    let mut slugs: HashMap<String, usize> = HashMap::new();
    let mut targets: HashMap<Uuid, usize> = HashMap::new();
    for item in &items {
        *slugs.entry(item.guide.slug.clone()).or_default() += 1;
        if let Some(p) = &item.matched_product {
            *targets.entry(p.id).or_default() += 1;
        }
    }
    for item in &mut items {
        if slugs[&item.guide.slug] > 1
            || item
                .matched_product
                .as_ref()
                .is_some_and(|p| targets[&p.id] > 1)
        {
            item.status = "conflict";
            item.messages
                .push("Duplicate slug or product target in this document.".into());
        }
    }
    let resolvable: HashSet<String> = items
        .iter()
        .filter(|i| i.status == "ready")
        .map(|i| i.guide.slug.clone())
        .chain(
            existing
                .iter()
                .filter(|e| {
                    !items
                        .iter()
                        .any(|i| i.guide.slug == e.slug && i.status != "existing")
                })
                .map(|e| e.slug.clone()),
        )
        .collect();
    for item in &mut items {
        for slug in &item.guide.related_slugs {
            if !resolvable.contains(slug) {
                item.warnings.push(format!(
                    "Related scent '{slug}' could not be resolved and will be skipped."
                ));
            }
        }
    }
    let mut summary = Summary {
        total: items.len(),
        ..Default::default()
    };
    for i in &items {
        match i.status {
            "ready" => summary.ready += 1,
            "existing" => summary.existing += 1,
            "unmatched_product" | "ambiguous_product" => summary.unmatched += 1,
            "conflict" => summary.conflicts += 1,
            _ => summary.invalid += 1,
        }
    }
    Preview { summary, items }
}
async fn load(
    conn: &mut PgConnection,
    doc: &Document,
    mappings: &BTreeMap<usize, Uuid>,
) -> Result<(Vec<Candidate>, Vec<Existing>), ApiError> {
    document_valid(doc, mappings)?;
    let names: Vec<_> = doc
        .guides
        .iter()
        .map(|g| normalized_name(&g.product_name))
        .collect();
    let ids: Vec<_> = mappings.values().copied().collect();
    let products: Vec<Candidate> = sql_stage("load_products", sqlx::query_as(
        "SELECT id,name,volume_ml,selling_price::text selling_price,
         coalesce(image_key ~ '^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}[.](jpg|png|webp)$',false) has_image,
         (archived_at IS NULL) active FROM hsi.products
         WHERE lower(btrim(regexp_replace(name, '[[:space:]]+', ' ', 'g')))=ANY($1) OR id=ANY($2)
         ORDER BY id LIMIT 5001")
        .bind(&names).bind(&ids).fetch_all(&mut *conn)).await?;
    if products.len() > 5000 {
        return Err(ApiError::invalid());
    }
    let ids: Vec<_> = products.iter().map(|p| p.id).collect();
    let slugs: Vec<_> = doc
        .guides
        .iter()
        .flat_map(|g| std::iter::once(g.slug.clone()).chain(g.related_slugs.iter().cloned()))
        .collect();
    let existing = sql_stage(
        "load_guides",
        sqlx::query_as(
            "SELECT id,product_id,slug,status FROM hsi.scent_guides
        WHERE product_id=ANY($1) OR slug=ANY($2)",
        )
        .bind(&ids)
        .bind(&slugs)
        .fetch_all(&mut *conn),
    )
    .await?;
    Ok((products, existing))
}
pub async fn preview(
    _: Authenticated,
    State(s): State<AppState>,
    ApiJson(r): ApiJson<PreviewRequest>,
) -> Result<Json<Preview>, ApiError> {
    let mut conn = sql_stage("pool_acquire", s.0.pool.acquire()).await?;
    let (products, existing) = load(&mut conn, &r.document, &r.mappings).await?;
    Ok(Json(analyze(
        &r.document,
        &r.mappings,
        &products,
        &existing,
    )))
}

pub async fn commit(
    _: Authenticated,
    State(s): State<AppState>,
    ApiJson(r): ApiJson<CommitRequest>,
) -> Result<Json<CommitResult>, ApiError> {
    document_valid(&r.document, &r.mappings)?;
    if !selection_valid(&r) {
        return Err(ApiError::invalid());
    }
    let payload = serde_json::to_vec(&r).map_err(|_| ApiError::invalid())?;
    let mut conn = sql_stage("pool_acquire", s.0.pool.acquire()).await?;
    let mut tx = sql_stage("transaction_start", (&mut *conn).begin()).await?;
    let start = Instant::now();
    tracing::info!(
        operation = "scent-guide.import",
        stage = "claim",
        "import stage started"
    );
    let claimed = claim_checked(&mut tx, "scent-guide.import", r.key, &payload, r.key)
        .await
        .map_err(|e| match e {
            ClaimError::Database(e) => database_error("claim", e),
            ClaimError::Conflict => conflict(),
        })?;
    tracing::info!(
        operation = "scent-guide.import",
        stage = "claim",
        elapsed_ms = start.elapsed().as_millis(),
        "import stage finished"
    );
    if claimed.is_some() {
        return Ok(Json(CommitResult {
            created: vec![],
            skipped: r
                .selected
                .iter()
                .map(|i| r.document.guides[*i].slug.clone())
                .collect(),
            warnings: vec!["This import was already processed.".into()],
            already_processed: true,
        }));
    }
    let mut ids: Vec<_> = r.selected.iter().map(|i| r.mappings[i]).collect();
    ids.sort();
    ids.dedup();
    sql_stage(
        "product_lock",
        sqlx::query("SELECT id FROM hsi.products WHERE id=ANY($1) ORDER BY id FOR UPDATE")
            .bind(&ids)
            .fetch_all(&mut *tx),
    )
    .await?;
    let (products, existing) = load(&mut tx, &r.document, &r.mappings).await?;
    let start = Instant::now();
    let preview = analyze(&r.document, &r.mappings, &products, &existing);
    tracing::info!(
        operation = "scent-guide.import",
        stage = "validation",
        elapsed_ms = start.elapsed().as_millis(),
        "import stage finished"
    );
    if r.selected
        .iter()
        .any(|i| preview.items[*i].status != "ready")
    {
        return Err(conflict());
    }

    let mut resolved: HashMap<String, Uuid> = existing
        .iter()
        .filter(|e| {
            !preview
                .items
                .iter()
                .any(|i| i.guide.slug == e.slug && i.status != "existing")
        })
        .map(|e| (e.slug.clone(), e.id))
        .collect();
    let mut batch = Vec::new();
    let mut created = Vec::new();
    for i in &r.selected {
        let g = &r.document.guides[*i];
        let id = Uuid::new_v4();
        let v = clean_input(guide_input(g, r.mappings[i], vec![]))?;
        resolved.insert(g.slug.clone(), id);
        batch.push((id, v));
        created.push(g.slug.clone());
    }
    let mut warnings = Vec::new();
    let mut notes = Vec::new();
    let mut occasions = Vec::new();
    let mut related = Vec::new();
    for (index, i) in r.selected.iter().enumerate() {
        let g = &r.document.guides[*i];
        let id = batch[index].0;
        let (links, missing) = resolve_related(g, &resolved);
        warnings.extend(missing);
        let v = clean_input(guide_input(g, r.mappings[i], links))?;
        if v.related_ids.contains(&id) {
            return Err(ApiError::validation());
        }
        for (order, note) in v.main_notes.iter().enumerate() {
            notes.push((Uuid::new_v4(), id, note.clone(), order as i32));
        }
        for occasion in &v.best_for {
            occasions.push((id, occasion.clone()));
        }
        for (order, other) in v.related_ids.iter().enumerate() {
            related.push((id, *other, order as i32));
        }
        warnings.extend(
            preview.items[*i]
                .warnings
                .iter()
                .filter(|w| w.starts_with("Add a product image"))
                .map(|w| format!("{}: {w}", g.slug)),
        );
    }
    // All rows are new. Insert each table in one round trip and preserve explicit ordering.
    let mut guides = QueryBuilder::<Postgres>::new(
        "INSERT INTO hsi.scent_guides(id,product_id,slug,short_description,description,scent_profile,weather_rating,is_featured,sort_order) ",
    );
    guides.push_values(&batch, |mut row, (id, v)| {
        row.push_bind(*id)
            .push_bind(v.product_id)
            .push_bind(&v.slug)
            .push_bind(&v.short_description)
            .push_bind(&v.description)
            .push_bind(&v.scent_profile)
            .push_bind(v.weather_rating)
            .push_bind(v.is_featured)
            .push_bind(v.sort_order);
    });
    sql_stage("insert_guides", guides.build().execute(&mut *tx)).await?;
    if !notes.is_empty() {
        let mut query = QueryBuilder::<Postgres>::new(
            "INSERT INTO hsi.scent_guide_notes(id,guide_id,note_name,sort_order) ",
        );
        query.push_values(&notes, |mut row, (id, guide, note, order)| {
            row.push_bind(*id)
                .push_bind(*guide)
                .push_bind(note)
                .push_bind(*order);
        });
        sql_stage("insert_notes", query.build().execute(&mut *tx)).await?;
    }
    if !occasions.is_empty() {
        let guide_ids: Vec<_> = occasions.iter().map(|(id, _)| *id).collect();
        let slugs: Vec<_> = occasions.iter().map(|(_, slug)| slug.clone()).collect();
        let result = sql_stage(
            "insert_occasions",
            sqlx::query(
                "INSERT INTO hsi.scent_guide_occasions(guide_id,occasion_id)
             SELECT x.guide_id,o.id FROM unnest($1::uuid[],$2::text[]) AS x(guide_id,slug)
             JOIN hsi.scent_occasions o ON o.slug=x.slug",
            )
            .bind(&guide_ids)
            .bind(&slugs)
            .execute(&mut *tx),
        )
        .await?;
        if result.rows_affected() != occasions.len() as u64 {
            return Err(ApiError::internal());
        }
    }
    if !related.is_empty() {
        let mut query = QueryBuilder::<Postgres>::new(
            "INSERT INTO hsi.scent_guide_related(guide_id,related_guide_id,sort_order) ",
        );
        query.push_values(&related, |mut row, (id, other, order)| {
            row.push_bind(*id).push_bind(*other).push_bind(*order);
        });
        sql_stage("insert_related", query.build().execute(&mut *tx)).await?;
    }
    sql_stage("commit", tx.commit()).await?;
    Ok(Json(CommitResult {
        created,
        skipped: preview
            .items
            .iter()
            .filter(|i| i.status == "existing")
            .map(|i| i.guide.slug.clone())
            .collect(),
        warnings,
        already_processed: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn template() -> Document {
        serde_json::from_str(include_str!(
            "../../../../frontend/src/features/scents/data/hsi-scent-guide-template.json"
        ))
        .unwrap()
    }
    fn product(name: &str) -> Candidate {
        Candidate {
            id: Uuid::new_v4(),
            name: name.into(),
            volume_ml: 50,
            selling_price: "100.00".into(),
            has_image: false,
            active: true,
        }
    }
    #[test]
    fn selection_related_and_error_categories() {
        let doc = template();
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let mut request = CommitRequest {
            document: doc.clone(),
            mappings: BTreeMap::from([(0, a), (1, b)]),
            selected: vec![0, 1],
            key: Uuid::new_v4(),
        };
        assert!(selection_valid(&request));
        request.selected = vec![0, 0];
        assert!(!selection_valid(&request));
        request.selected = vec![2];
        assert!(!selection_valid(&request));
        request.selected = vec![100];
        assert!(!selection_valid(&request));
        let resolved = HashMap::from([("myself".into(), b)]);
        let (links, warnings) = resolve_related(&doc.guides[0], &resolved);
        assert_eq!(links, vec![b]);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("p-sixty-7"));
        assert_eq!(
            database_error("pool", sqlx::Error::PoolTimedOut).status,
            axum::http::StatusCode::SERVICE_UNAVAILABLE
        );
        assert_eq!(
            database_error("query", sqlx::Error::Protocol("test".into())).status,
            axum::http::StatusCode::INTERNAL_SERVER_ERROR
        );
    }
    #[tokio::test]
    async fn import_body_limit_accepts_reviewed_batch_and_rejects_oversize() {
        use axum::{
            Router,
            body::Body,
            extract::DefaultBodyLimit,
            http::{Request, StatusCode},
            routing::post,
        };
        use tower::ServiceExt;
        async fn accept(ApiJson(_): ApiJson<CommitRequest>) -> StatusCode {
            StatusCode::NO_CONTENT
        }
        let app = Router::new()
            .merge(
                Router::new()
                    .route("/commit", post(accept))
                    .layer(DefaultBodyLimit::max(1024 * 1024)),
            )
            .layer(DefaultBodyLimit::max(8192));
        let request = CommitRequest {
            document: template(),
            mappings: (0..8).map(|i| (i, Uuid::new_v4())).collect(),
            selected: (0..8).collect(),
            key: Uuid::new_v4(),
        };
        let payload = serde_json::to_string(&request).unwrap();
        for (padding, expected) in [
            (9000, StatusCode::NO_CONTENT),
            (1024 * 1024, StatusCode::PAYLOAD_TOO_LARGE),
        ] {
            let response = app
                .clone()
                .oneshot(
                    Request::post("/commit")
                        .header("content-type", "application/json")
                        .body(Body::from(format!("{payload}{}", " ".repeat(padding))))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), expected);
        }
    }
    #[test]
    fn bundled_document_and_validation() {
        let doc = template();
        assert!(document_valid(&doc, &BTreeMap::new()).is_ok());
        assert_eq!(doc.guides.len(), 8);
        assert_eq!(doc.guides[1].product_name, "Myself");
        for g in &doc.guides {
            assert_eq!(g.main_notes.len(), 3);
            assert!(validate_guide(g).is_ok());
        }
        assert!(serde_json::from_str::<Document>("{").is_err());
        let mut bad = doc.clone();
        bad.schema_version = 2;
        assert!(document_valid(&bad, &BTreeMap::new()).is_err());
        bad.schema_version = 1;
        bad.guides.clear();
        assert!(document_valid(&bad, &BTreeMap::new()).is_err());
        bad.guides = vec![doc.guides[0].clone(); 101];
        assert!(document_valid(&bad, &BTreeMap::new()).is_err());
        for case in 0..6 {
            let mut g = doc.guides[0].clone();
            match case {
                0 => g.weather_rating = 6,
                1 => g.best_for.push("unknown".into()),
                2 => g.main_notes.push(" apple ".into()),
                3 => g.main_notes.push("x".repeat(81)),
                4 => g.related_slugs.push(g.slug.clone()),
                _ => g.related_slugs.push("bad--slug".into()),
            }
            assert!(validate_guide(&g).is_err());
        }
    }
    #[test]
    fn matching_conflicts_and_relationship_warnings() {
        let mut doc = template();
        doc.guides.truncate(2);
        let a = product("  Y   EDP ");
        let b = product("Myself");
        let p = analyze(&doc, &BTreeMap::new(), &[a.clone(), b.clone()], &[]);
        assert_eq!(p.summary.ready, 2);
        assert!(p.items[0].warnings.iter().any(|w| w.contains("p-sixty-7")));
        assert!(!p.items[0].warnings.iter().any(|w| w.contains("'myself'")));
        let duplicate = product("Y EDP");
        let p = analyze(
            &doc,
            &BTreeMap::new(),
            &[a.clone(), duplicate, b.clone()],
            &[],
        );
        assert_eq!(p.items[0].status, "ambiguous_product");
        let mut archived = a.clone();
        archived.active = false;
        assert_eq!(
            analyze(&doc, &BTreeMap::new(), &[archived], &[]).items[0].status,
            "unmatched_product"
        );
        let mappings = BTreeMap::from([(0, a.id), (1, a.id)]);
        assert_eq!(
            analyze(&doc, &mappings, std::slice::from_ref(&a), &[])
                .summary
                .conflicts,
            2
        );
        let old = Existing {
            id: Uuid::new_v4(),
            product_id: a.id,
            slug: "y-edp".into(),
            status: "published".into(),
        };
        assert_eq!(
            analyze(
                &doc,
                &BTreeMap::new(),
                &[a.clone(), b.clone()],
                std::slice::from_ref(&old)
            )
            .items[0]
                .status,
            "existing"
        );
        let other = Existing {
            product_id: Uuid::new_v4(),
            ..old
        };
        assert_eq!(
            analyze(&doc, &BTreeMap::new(), &[a, b], &[other]).items[0].status,
            "conflict"
        );
        doc.guides[1].slug = doc.guides[0].slug.clone();
        assert_eq!(
            analyze(
                &doc,
                &BTreeMap::new(),
                &[product("Y EDP"), product("Myself")],
                &[]
            )
            .summary
            .conflicts,
            2
        );
    }
}
