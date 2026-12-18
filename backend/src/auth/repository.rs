use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

#[derive(FromRow)]
pub struct UserRecord {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub is_active: bool,
    pub credential_version: i64,
}
#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Owner {
    pub id: Uuid,
    pub email: String,
    pub display_name: Option<String>,
}
#[derive(FromRow)]
pub struct SessionRecord {
    pub session_id: Uuid,
    pub id: Uuid,
    pub email: String,
    pub display_name: Option<String>,
}
impl SessionRecord {
    pub fn owner(&self) -> Owner {
        Owner {
            id: self.id,
            email: self.email.clone(),
            display_name: self.display_name.clone(),
        }
    }
}
pub async fn find_user(pool: &PgPool, email: &str) -> Result<Option<UserRecord>, sqlx::Error> {
    sqlx::query_as("SELECT id, email, password_hash, is_active, credential_version FROM hsi.users WHERE email = $1")
        .bind(email).fetch_optional(pool).await
}
pub async fn lock_user(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<UserRecord>, sqlx::Error> {
    sqlx::query_as("SELECT id, email, password_hash, is_active, credential_version FROM hsi.users WHERE id = $1 FOR UPDATE")
        .bind(id).fetch_optional(conn).await
}
pub async fn session(pool: &PgPool, digest: &[u8]) -> Result<Option<SessionRecord>, sqlx::Error> {
    sqlx::query_as("SELECT s.id AS session_id, u.id, u.email, u.display_name FROM hsi.sessions s JOIN hsi.users u ON u.id = s.user_id WHERE s.token_hash = $1 AND s.revoked_at IS NULL AND s.expires_at > now() AND u.is_active")
        .bind(digest).fetch_optional(pool).await
}
pub async fn session_valid(
    conn: &mut PgConnection,
    session_id: Uuid,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let found: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM hsi.sessions WHERE id = $1 AND user_id = $2 AND revoked_at IS NULL AND expires_at > now()")
        .bind(session_id).bind(user_id).fetch_optional(conn).await?;
    Ok(found.is_some())
}
pub async fn insert_session(
    conn: &mut PgConnection,
    id: Uuid,
    user_id: Uuid,
    digest: &[u8],
    expires: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO hsi.sessions (id, user_id, token_hash, expires_at) VALUES ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(user_id)
    .bind(digest)
    .bind(expires)
    .execute(conn)
    .await?;
    Ok(())
}
pub async fn revoke_digest(conn: &mut PgConnection, digest: &[u8]) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE hsi.sessions SET revoked_at = now() WHERE token_hash = $1 AND revoked_at IS NULL",
    )
    .bind(digest)
    .execute(conn)
    .await?;
    Ok(())
}
pub async fn revoke_all(conn: &mut PgConnection, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE hsi.sessions SET revoked_at = now() WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(user_id)
    .execute(conn)
    .await?;
    Ok(())
}
pub async fn change_hash(
    conn: &mut PgConnection,
    user_id: Uuid,
    hash: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE hsi.users SET password_hash = $2, credential_version = credential_version + 1, password_changed_at = now(), updated_at = now() WHERE id = $1")
        .bind(user_id).bind(hash).execute(conn).await?;
    Ok(())
}
pub async fn insert_owner(pool: &PgPool, email: &str, hash: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO hsi.users (id, email, password_hash) VALUES ($1, $2, $3)")
        .bind(Uuid::new_v4())
        .bind(email)
        .bind(hash)
        .execute(pool)
        .await?;
    Ok(())
}
