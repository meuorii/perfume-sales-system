use crate::{
    app::AppState,
    auth::{repository::Owner, service, session},
    error::ApiError,
    middleware::authentication::Authenticated,
};
use axum::{
    Json, Router,
    extract::{ConnectInfo, FromRequestParts, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header::SET_COOKIE, request::Parts},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, SocketAddr};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LoginRequest {
    email: String,
    password: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ChangeRequest {
    current_password: String,
    new_password: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionResponse {
    user: Owner,
    csrf_token: String,
}

struct ClientIp(Option<IpAddr>);
impl<S: Send + Sync> FromRequestParts<S> for ClientIp {
    type Rejection = std::convert::Infallible;
    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(
            parts
                .extensions
                .get::<ConnectInfo<SocketAddr>>()
                .map(|c| c.0.ip()),
        ))
    }
}
fn json<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    body.map(|Json(value)| value)
        .map_err(|_| ApiError::invalid())
}
fn response(
    state: &AppState,
    user: Owner,
    id: uuid::Uuid,
) -> Result<Json<SessionResponse>, ApiError> {
    let csrf_token =
        session::csrf_token(&state.0.csrf_secret, id).map_err(|_| ApiError::internal())?;
    Ok(Json(SessionResponse { user, csrf_token }))
}
fn with_cookie(
    mut response: Response,
    state: &AppState,
    token: &str,
    ttl: i64,
) -> Result<Response, ApiError> {
    let cookie = session::cookie_header(token, state.0.secure_cookie, ttl)
        .map_err(|_| ApiError::internal())?;
    response.headers_mut().insert(SET_COOKIE, cookie);
    Ok(response)
}
async fn login(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    body: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<Response, ApiError> {
    let body = json(body)?;
    if body.email.len() > 320 {
        return Err(ApiError::validation());
    }
    let previous = session::cookie_token(&headers);
    let (user, id, token) = service::login(&state, body.email, body.password, ip, previous).await?;
    with_cookie(
        response(&state, user, id)?.into_response(),
        &state,
        &token,
        state.0.session_seconds,
    )
}
async fn inspect(
    State(state): State<AppState>,
    auth: Authenticated,
) -> Result<Json<SessionResponse>, ApiError> {
    response(&state, auth.owner, auth.session_id)
}
async fn logout(
    State(state): State<AppState>,
    auth: Result<Authenticated, ApiError>,
) -> Result<Response, ApiError> {
    match auth {
        Ok(auth) => {
            sqlx::query(
                "UPDATE hsi.sessions SET revoked_at = now() WHERE id = $1 AND revoked_at IS NULL",
            )
            .bind(auth.session_id)
            .execute(&state.0.pool)
            .await
            .map_err(ApiError::database)?;
            tracing::info!("owner session revoked");
        }
        Err(e) if e.status == StatusCode::UNAUTHORIZED => {}
        Err(e) => return Err(e),
    }
    with_cookie(StatusCode::NO_CONTENT.into_response(), &state, "", 0)
}
async fn change_password(
    State(state): State<AppState>,
    auth: Authenticated,
    ClientIp(ip): ClientIp,
    body: Result<Json<ChangeRequest>, JsonRejection>,
) -> Result<Response, ApiError> {
    let body = json(body)?;
    service::change_password(
        &state,
        auth.owner.id,
        auth.session_id,
        body.current_password,
        body.new_password,
        ip,
    )
    .await?;
    with_cookie(StatusCode::NO_CONTENT.into_response(), &state, "", 0)
}
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/login", post(login))
        .route("/session", get(inspect))
        .route("/logout", post(logout))
        .route("/change-password", post(change_password))
}
