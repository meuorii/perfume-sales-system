use super::common::{ApiJson, conflict, db, invalid};
use crate::{app::AppState, error::ApiError, middleware::authentication::Authenticated};
use axum::{Json, extract::State};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Business {
    pub business_name: String,
    pub contact_number: Option<String>,
    pub contact_email: Option<String>,
    pub business_address: Option<String>,
    pub version: i64,
}
#[derive(Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Receipts {
    pub receipt_name: Option<String>,
    pub receipt_show_contacts: bool,
    pub receipt_footer: Option<String>,
    pub version: i64,
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub business_name: String,
    pub contact_number: Option<String>,
    pub contact_email: Option<String>,
    pub address: Option<String>,
    pub footer: Option<String>,
    pub legacy: bool,
}
fn text(s: &str, max: usize) -> Result<String, ApiError> {
    let s = s.trim();
    if s.is_empty() || s.chars().count() > max || s.chars().any(char::is_control) {
        return Err(invalid());
    }
    Ok(s.to_owned())
}
fn optional(s: Option<String>, max: usize) -> Result<Option<String>, ApiError> {
    s.filter(|v| !v.trim().is_empty())
        .map(|v| text(&v, max))
        .transpose()
}
fn email(s: &str) -> bool {
    let Some((local, domain)) = s.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !local.contains('@')
        && domain.contains('.')
        && domain.split('.').all(|part| {
            !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
        && !s.chars().any(char::is_whitespace)
}
pub async fn business(
    _: Authenticated,
    State(s): State<AppState>,
) -> Result<Json<Business>, ApiError> {
    Ok(Json(sqlx::query_as("SELECT business_name,contact_number,contact_email,business_address,version FROM hsi.business_settings WHERE singleton")
      .fetch_one(&s.0.pool).await.map_err(db)?))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BusinessInput {
    pub business_name: String,
    pub contact_number: Option<String>,
    pub contact_email: Option<String>,
    pub business_address: Option<String>,
    pub version: i64,
}
pub async fn update_business(
    _: Authenticated,
    State(s): State<AppState>,
    ApiJson(b): ApiJson<BusinessInput>,
) -> Result<Json<Business>, ApiError> {
    let name = text(&b.business_name, 120)?;
    let number = optional(b.contact_number, 40)?;
    let mail = optional(b.contact_email, 254)?;
    if mail.as_deref().is_some_and(|v| !email(v)) {
        return Err(ApiError::field("contactEmail", "Enter a valid email."));
    }
    let address = optional(b.business_address, 300)?;
    let row=sqlx::query_as("UPDATE hsi.business_settings SET business_name=$1,contact_number=$2,contact_email=$3,business_address=$4,version=version+1,updated_at=now() WHERE singleton AND version=$5 RETURNING business_name,contact_number,contact_email,business_address,version")
      .bind(name).bind(number).bind(mail).bind(address).bind(b.version).fetch_optional(&s.0.pool).await.map_err(db)?.ok_or_else(conflict)?;
    Ok(Json(row))
}
pub async fn receipts(
    _: Authenticated,
    State(s): State<AppState>,
) -> Result<Json<Receipts>, ApiError> {
    Ok(Json(sqlx::query_as("SELECT receipt_name,receipt_show_contacts,receipt_footer,version FROM hsi.business_settings WHERE singleton")
      .fetch_one(&s.0.pool).await.map_err(db)?))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReceiptInput {
    pub receipt_name: Option<String>,
    pub receipt_show_contacts: bool,
    pub receipt_footer: Option<String>,
    pub version: i64,
}
pub async fn update_receipts(
    _: Authenticated,
    State(s): State<AppState>,
    ApiJson(b): ApiJson<ReceiptInput>,
) -> Result<Json<Receipts>, ApiError> {
    let name = optional(b.receipt_name, 120)?;
    let footer = optional(b.receipt_footer, 500)?;
    let row=sqlx::query_as("UPDATE hsi.business_settings SET receipt_name=$1,receipt_show_contacts=$2,receipt_footer=$3,version=version+1,updated_at=now() WHERE singleton AND version=$4 RETURNING receipt_name,receipt_show_contacts,receipt_footer,version")
      .bind(name).bind(b.receipt_show_contacts).bind(footer).bind(b.version).fetch_optional(&s.0.pool).await.map_err(db)?.ok_or_else(conflict)?;
    Ok(Json(row))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_settings() {
        assert!(email("owner@example.com"));
        assert!(!email("bad@"));
        assert!(!email("a@b@c.com"));
        assert!(text(" ", 120).is_err());
        assert!(text("bad\nname", 120).is_err());
        assert_eq!(optional(Some("  ".into()), 40).unwrap(), None);
    }
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Inquiry {
    pub messenger_url: Option<String>,
    pub version: i64,
}
fn messenger_url(value: Option<String>) -> Result<Option<String>, ApiError> {
    let Some(value) = value.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty()) else {
        return Ok(None);
    };
    let parsed = url::Url::parse(&value).map_err(|_| {
        ApiError::field(
            "messengerUrl",
            "Enter a supported HTTPS Facebook or Messenger link.",
        )
    })?;
    let host = parsed.host_str().unwrap_or("");
    let path = parsed.path().trim_matches('/');
    if value.len() > 300
        || parsed.scheme() != "https"
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.port().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
        || !matches!(
            host,
            "m.me" | "facebook.com" | "www.facebook.com" | "messenger.com" | "www.messenger.com"
        )
        || path.is_empty()
        || !path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'_' | b'-'))
    {
        return Err(ApiError::field(
            "messengerUrl",
            "Enter a supported HTTPS Facebook or Messenger link.",
        ));
    }
    Ok(Some(value))
}
#[cfg(test)]
mod inquiry_tests {
    use super::*;
    #[test]
    fn only_supported_secure_destinations() {
        assert!(messenger_url(Some("https://m.me/hsi".into())).is_ok());
        assert!(messenger_url(None).unwrap().is_none());
        for url in [
            "javascript:alert(1)",
            "http://m.me/hsi",
            "https://m.me.evil.test/hsi",
            "https://m.me@evil.test/hsi",
            "https://m.me/hsi?x=1",
        ] {
            assert!(messenger_url(Some(url.into())).is_err());
        }
    }
}
pub async fn inquiry(
    _: Authenticated,
    State(s): State<AppState>,
) -> Result<Json<Inquiry>, ApiError> {
    Ok(Json(
        sqlx::query_as("SELECT messenger_url,version FROM hsi.business_settings WHERE singleton")
            .fetch_one(&s.0.pool)
            .await
            .map_err(db)?,
    ))
}
pub async fn update_inquiry(
    _: Authenticated,
    State(s): State<AppState>,
    ApiJson(v): ApiJson<Inquiry>,
) -> Result<Json<Inquiry>, ApiError> {
    let url = messenger_url(v.messenger_url)?;
    let result = sqlx::query_as(
        "UPDATE hsi.business_settings SET messenger_url=$1,version=version+1,updated_at=now()
      WHERE singleton AND version=$2 RETURNING messenger_url,version",
    )
    .bind(url)
    .bind(v.version)
    .fetch_optional(&s.0.pool)
    .await
    .map_err(db)?
    .ok_or_else(conflict)?;
    Ok(Json(result))
}
