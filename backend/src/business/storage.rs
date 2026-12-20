use super::{common::*, products::lock};
use crate::{app::AppState, error::ApiError, middleware::authentication::Authenticated};
use axum::{
    Json,
    body::Bytes,
    extract::State,
    http::{
        HeaderMap, HeaderValue,
        header::{AUTHORIZATION, CONTENT_TYPE},
    },
    response::{IntoResponse, Response},
};
use image::{ImageFormat, ImageReader, Limits};
use reqwest::{Client, Method};
use std::{io::Cursor, time::Duration};
use url::Url;
use uuid::Uuid;
use zeroize::Zeroizing;

const MAX: usize = 5 * 1024 * 1024;
pub struct Storage {
    client: Client,
    base: Url,
    key: Zeroizing<String>,
}
impl Storage {
    pub fn from_env() -> Result<Option<Self>, &'static str> {
        let url = std::env::var("SUPABASE_STORAGE_URL").unwrap_or_default();
        let key = Zeroizing::new(std::env::var("SUPABASE_STORAGE_KEY").unwrap_or_default());
        if url.is_empty() && key.is_empty() {
            return Ok(None);
        }
        let base = Url::parse(&url).map_err(|_| "Invalid SUPABASE_STORAGE_URL")?;
        let host = base.host_str().unwrap_or("");
        if base.scheme() != "https"
            || !host.ends_with(".supabase.co")
            || host.trim_end_matches(".supabase.co").contains('.')
            || !base.username().is_empty()
            || base.password().is_some()
            || base.port().is_some()
            || base.path() != "/"
            || base.query().is_some()
            || base.fragment().is_some()
            || key.is_empty()
        {
            return Err("Storage requires a hosted Supabase HTTPS project URL and a server key");
        }
        let client = Client::builder()
            .timeout(Duration::from_secs(12))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| "Cannot initialize storage client")?;
        Ok(Some(Self { client, base, key }))
    }
    fn request(&self, method: Method, path: &str) -> Result<reqwest::RequestBuilder, ApiError> {
        let url = self.base.join(path).map_err(|_| ApiError::internal())?;
        let mut key = HeaderValue::from_str(&self.key).map_err(|_| ApiError::internal())?;
        key.set_sensitive(true);
        let mut request = self.client.request(method, url).header("apikey", key);
        if !self.key.starts_with("sb_secret_") {
            let mut auth = HeaderValue::from_str(&format!("Bearer {}", *self.key))
                .map_err(|_| ApiError::internal())?;
            auth.set_sensitive(true);
            request = request.header(AUTHORIZATION, auth);
        }
        Ok(request)
    }
    async fn put(&self, key: &str, mime: &str, bytes: Vec<u8>) -> Result<(), ApiError> {
        let response = self
            .request(
                Method::POST,
                &format!("storage/v1/object/product-images/{key}"),
            )?
            .header(CONTENT_TYPE, mime)
            .body(bytes)
            .send()
            .await
            .map_err(|_| ApiError::unavailable())?;
        if !response.status().is_success() {
            return Err(ApiError::unavailable());
        }
        Ok(())
    }
    async fn delete(&self, key: &str) -> Result<(), ApiError> {
        let response = self
            .request(Method::DELETE, "storage/v1/object/product-images")?
            .json(&serde_json::json!({"prefixes":[key]}))
            .send()
            .await
            .map_err(|_| ApiError::unavailable())?;
        if !response.status().is_success() {
            return Err(ApiError::unavailable());
        }
        Ok(())
    }
}
fn validate(bytes: &[u8], mime: &str) -> Result<(Vec<u8>, &'static str, &'static str), ApiError> {
    if bytes.is_empty() || bytes.len() > MAX {
        return Err(invalid());
    }
    let format = image::guess_format(bytes).map_err(|_| invalid())?;
    let (expected, ext) = match format {
        ImageFormat::Jpeg => ("image/jpeg", "jpg"),
        ImageFormat::Png => ("image/png", "png"),
        ImageFormat::WebP => ("image/webp", "webp"),
        _ => return Err(invalid()),
    };
    if mime != expected {
        return Err(invalid());
    }
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().map_err(|_| invalid())?;
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, format).map_err(|_| invalid())?;
    let out = out.into_inner();
    if out.len() > MAX {
        return Err(invalid());
    }
    Ok((out, expected, ext))
}
pub(super) fn valid_key(key: &str) -> bool {
    let Some((id, ext)) = key.rsplit_once('.') else {
        return false;
    };
    Uuid::parse_str(id).is_ok() && matches!(ext, "jpg" | "png" | "webp")
}
async fn cleanup(s: &AppState, key: &str) {
    if !valid_key(key) {
        return;
    }
    let unused = sqlx::query_scalar::<_, bool>(
        "SELECT NOT EXISTS(SELECT 1 FROM hsi.products WHERE image_key=$1)",
    )
    .bind(key)
    .fetch_one(&s.0.pool)
    .await
    .unwrap_or(false);
    if !unused {
        return;
    }
    if let Some(store) = &s.0.storage {
        if store.delete(key).await.is_ok() {
            if sqlx::query("DELETE FROM hsi.storage_cleanup WHERE object_key=$1")
                .bind(key)
                .execute(&s.0.pool)
                .await
                .is_err()
            {
                tracing::warn!("storage cleanup queue update failed");
            }
        } else {
            tracing::warn!("storage object cleanup deferred");
        }
    }
}
pub async fn upload(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Result<Json<serde_json::Value>, ApiError> {
    let store = s.0.storage.as_ref().ok_or_else(ApiError::unavailable)?;
    let mime = headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(invalid)?
        .to_owned();
    let (data, mime, ext) = tokio::task::spawn_blocking(move || validate(&bytes, &mime))
        .await
        .map_err(|_| ApiError::internal())??;
    let key = format!("{}.{}", Uuid::new_v4(), ext);
    // Queue before upload so an interrupted request can be recovered.
    sqlx::query("INSERT INTO hsi.storage_cleanup(object_key) VALUES($1)")
        .bind(&key)
        .execute(&s.0.pool)
        .await
        .map_err(db)?;
    // An interrupted upload may still finish remotely. Keep the queued key for
    // delayed cleanup instead of forgetting it after an uncertain response.
    store.put(&key, mime, data).await?;
    let result = async {
        let mut tx = s.0.pool.begin().await.map_err(db)?;
        let p = lock(&mut tx, id).await?;
        if p.archived_at.is_some() {
            return Err(conflict());
        }
        sqlx::query(
            "UPDATE hsi.products SET image_key=$2,version=version+1,updated_at=now() WHERE id=$1",
        )
        .bind(id)
        .bind(&key)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        sqlx::query("DELETE FROM hsi.storage_cleanup WHERE object_key=$1")
            .bind(&key)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        if let Some(old) = &p.image_key {
            sqlx::query(
                "INSERT INTO hsi.storage_cleanup(object_key) VALUES($1) ON CONFLICT DO NOTHING",
            )
            .bind(old)
            .execute(&mut *tx)
            .await
            .map_err(db)?;
        }
        tx.commit().await.map_err(db)?;
        Ok::<_, ApiError>(p.image_key)
    }
    .await;
    match result {
        Ok(old) => {
            if let Some(old) = old {
                cleanup(&s, &old).await;
            }
        }
        Err(e) => return Err(e),
    }
    Ok(Json(serde_json::json!({"ok":true})))
}
pub async fn remove(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let mut tx = s.0.pool.begin().await.map_err(db)?;
    let p = lock(&mut tx, id).await?;
    sqlx::query(
        "UPDATE hsi.products SET image_key=NULL,version=version+1,updated_at=now() WHERE id=$1",
    )
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(db)?;
    if let Some(key) = &p.image_key {
        sqlx::query(
            "INSERT INTO hsi.storage_cleanup(object_key) VALUES($1) ON CONFLICT DO NOTHING",
        )
        .bind(key)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
    }
    tx.commit().await.map_err(db)?;
    if let Some(key) = p.image_key {
        cleanup(&s, &key).await;
    }
    Ok(Json(serde_json::json!({"ok":true})))
}
pub async fn download(
    _: Authenticated,
    State(s): State<AppState>,
    ApiPath(id): ApiPath<Uuid>,
) -> Result<Response, ApiError> {
    let store = s.0.storage.as_ref().ok_or_else(ApiError::unavailable)?;
    let p = super::products::find(&s.0.pool, id).await?;
    let key = p.image_key.filter(|k| valid_key(k)).ok_or_else(missing)?;
    read_image(store, &key).await
}

pub(super) async fn read_image(store: &Storage, key: &str) -> Result<Response, ApiError> {
    if !valid_key(key) {
        return Err(missing());
    }
    let mut response = store
        .request(
            Method::GET,
            &format!("storage/v1/object/authenticated/product-images/{key}"),
        )?
        .send()
        .await
        .map_err(|_| ApiError::unavailable())?;
    if !response.status().is_success() {
        return Err(ApiError::unavailable());
    }
    let mut data = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| ApiError::unavailable())?
    {
        if data.len() + chunk.len() > MAX {
            return Err(ApiError::unavailable());
        }
        data.extend_from_slice(&chunk);
    }
    let mime = if key.ends_with(".jpg") {
        "image/jpeg"
    } else if key.ends_with(".png") {
        "image/png"
    } else {
        "image/webp"
    };
    Ok(([(CONTENT_TYPE, mime)], data).into_response())
}
pub async fn retry_cleanup(
    _: Authenticated,
    State(s): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    if s.0.storage.is_none() {
        return Err(ApiError::unavailable());
    }
    sweep(&s).await?;
    Ok(Json(serde_json::json!({"ok":true})))
}
pub async fn sweep(s: &AppState) -> Result<(), ApiError> {
    let keys: Vec<String> = sqlx::query_scalar("SELECT object_key FROM hsi.storage_cleanup WHERE created_at < now()-interval '1 hour' AND NOT EXISTS(SELECT 1 FROM hsi.products WHERE image_key=object_key) ORDER BY created_at LIMIT 50")
        .fetch_all(&s.0.pool).await.map_err(db)?;
    for key in keys {
        cleanup(s, &key).await;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid() {
        assert!(validate(b"not an image", "image/png").is_err());
        assert!(!valid_key("../secret.png"));
        assert!(valid_key(&format!("{}.png", Uuid::new_v4())));
    }
    #[test]
    fn accepts_decoded_png_and_rejects_mime_mismatch() {
        let mut c = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(2, 2)
            .write_to(&mut c, ImageFormat::Png)
            .unwrap();
        assert!(validate(c.get_ref(), "image/png").is_ok());
        assert!(validate(c.get_ref(), "image/jpeg").is_err());
    }
}
