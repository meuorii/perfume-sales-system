use crate::{
    app::AppState,
    auth::{password, repository as repo, session},
    error::ApiError,
};
use chrono::{Duration, Utc};
use std::net::IpAddr;
use uuid::Uuid;
use zeroize::Zeroizing;

async fn verify_password(
    state: &AppState,
    password: String,
    hash: String,
) -> Result<bool, ApiError> {
    let permit = state
        .0
        .password_work
        .clone()
        .try_acquire_owned()
        .map_err(|_| ApiError::limited(1))?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let password = Zeroizing::new(password);
        password::verify(&password, &hash)
    })
    .await
    .map_err(|_| ApiError::internal())
}
async fn hash_password(state: &AppState, password: String) -> Result<String, ApiError> {
    let permit = state
        .0
        .password_work
        .clone()
        .try_acquire_owned()
        .map_err(|_| ApiError::limited(1))?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        password::hash(&Zeroizing::new(password))
    })
    .await
    .map_err(|_| ApiError::internal())?
    .map_err(|_| ApiError::internal())
}
pub async fn login(
    state: &AppState,
    email: String,
    password: String,
    ip: Option<IpAddr>,
    previous: Option<String>,
) -> Result<(repo::Owner, Uuid, String), ApiError> {
    let normalized = password::normalize_email(&email).ok_or_else(ApiError::validation)?;
    if !password::valid_login_password(&password) {
        return Err(ApiError::validation());
    }
    state.0.limiter.attempt(ip, &normalized, "login")?;
    let user = repo::find_user(&state.0.pool, &normalized)
        .await
        .map_err(ApiError::database)?;
    let hash = user
        .as_ref()
        .map(|u| u.password_hash.clone())
        .unwrap_or_else(|| state.0.dummy_hash.clone());
    let valid = verify_password(state, password, hash).await?;
    let Some(user) = user else {
        return Err(ApiError::credentials());
    };
    if !valid || !user.is_active {
        return Err(ApiError::credentials());
    }

    // Serialize session creation with password changes and recheck the verified credential version.
    let mut tx = state.0.pool.begin().await.map_err(ApiError::database)?;
    let current = repo::lock_user(&mut tx, user.id)
        .await
        .map_err(ApiError::database)?
        .ok_or_else(ApiError::credentials)?;
    if !current.is_active || current.credential_version != user.credential_version {
        return Err(ApiError::credentials());
    }
    if let Some(previous) = previous {
        repo::revoke_digest(&mut tx, &session::token_hash(&previous))
            .await
            .map_err(ApiError::database)?;
    }
    let token = session::new_token();
    let session_id = Uuid::new_v4();
    let expires = Utc::now() + Duration::seconds(state.0.session_seconds);
    repo::insert_session(
        &mut tx,
        session_id,
        user.id,
        &session::token_hash(&token),
        expires,
    )
    .await
    .map_err(ApiError::database)?;
    let owner: repo::Owner =
        sqlx::query_as("SELECT id, email, display_name FROM hsi.users WHERE id = $1")
            .bind(user.id)
            .fetch_one(&mut *tx)
            .await
            .map_err(ApiError::database)?;
    tx.commit().await.map_err(ApiError::database)?;
    state.0.limiter.success(ip, &normalized, "login");
    tracing::info!("owner sign-in succeeded");
    Ok((owner, session_id, token))
}
pub async fn change_password(
    state: &AppState,
    owner_id: Uuid,
    session_id: Uuid,
    current: String,
    new: String,
    ip: Option<IpAddr>,
) -> Result<(), ApiError> {
    state
        .0
        .limiter
        .attempt(ip, &owner_id.to_string(), "password")?;
    if !password::valid_login_password(&current) || !password::valid_new_password(&new) {
        return Err(ApiError::validation());
    }
    let mut tx = state.0.pool.begin().await.map_err(ApiError::database)?;
    // Lock the owner before verifying and updating. Login rechecks the same lock/version.
    let user = repo::lock_user(&mut tx, owner_id)
        .await
        .map_err(ApiError::database)?
        .ok_or_else(ApiError::unauthenticated)?;
    if !user.is_active
        || !repo::session_valid(&mut tx, session_id, owner_id)
            .await
            .map_err(ApiError::database)?
    {
        return Err(ApiError::unauthenticated());
    }
    if !verify_password(state, current, user.password_hash).await? {
        return Err(ApiError::credentials());
    }
    let hash = hash_password(state, new).await?;
    repo::change_hash(&mut tx, owner_id, &hash)
        .await
        .map_err(ApiError::database)?;
    repo::revoke_all(&mut tx, owner_id)
        .await
        .map_err(ApiError::database)?;
    tx.commit().await.map_err(ApiError::database)?;
    state
        .0
        .limiter
        .success(ip, &owner_id.to_string(), "password");
    tracing::info!("owner password changed; sessions revoked");
    Ok(())
}
