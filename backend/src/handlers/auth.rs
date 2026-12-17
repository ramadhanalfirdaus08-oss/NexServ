//! Auth endpoints: first-run setup, login, logout, session info.
//!
//! These are intentionally NOT covered by the auth middleware.

use std::net::SocketAddr;

use axum::{
    extract::{ConnectInfo, Request, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    auth::{middleware, middleware::SessionResponse, password},
    dto::{HealthStatus, LoginRequest, LoginResponse, SetupRequest},
    errors::{ApiError, ApiResult},
    state::SharedState,
};

/// POST /auth/setup — create the admin account. Only works while the
/// users table is empty (first run).
pub async fn setup(
    State(state): State<SharedState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(body): Json<SetupRequest>,
) -> ApiResult<(StatusCode, Json<LoginResponse>)> {
    middleware::check_login_rate(&state, &addr.ip().to_string())?;

    let users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&state.db)
        .await?;
    if users > 0 {
        return Err(ApiError::conflict("Setup already completed"));
    }
    let username = body.username.trim().to_string();
    if username.is_empty() || username.len() > 64 {
        return Err(ApiError::bad_request("Username must be 1-64 characters"));
    }
    password::validate_password(&body.password)?;
    let hash = password::hash_password(&body.password)?;

    let user_id = format!("u_{}", Uuid::new_v4().simple());
    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query("INSERT INTO users (id, username, password_hash, created_at) VALUES (?1,?2,?3,?4)")
        .bind(&user_id)
        .bind(&username)
        .bind(&hash)
        .bind(&now)
        .execute(&state.db)
        .await
        .map_err(|e| {
            if e.to_string().contains("UNIQUE") {
                ApiError::conflict("Username already taken")
            } else {
                ApiError::from(e)
            }
        })?;

    crate::photo_index::notify(
        &state.db,
        "Admin account created",
        &format!("User {username} can now sign in."),
        crate::dto::NotificationLevel::Success,
    )
    .await;

    let login = issue_session(&state, &user_id, &username).await?;
    Ok((StatusCode::CREATED, Json(login)))
}

/// POST /auth/login — verify credentials, return a bearer token.
pub async fn login(
    State(state): State<SharedState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Json(body): Json<LoginRequest>,
) -> ApiResult<Json<LoginResponse>> {
    middleware::check_login_rate(&state, &addr.ip().to_string())?;

    let row: Option<(String, String, String)> = sqlx::query_as(
        "SELECT id, username, password_hash FROM users WHERE username = ?1 COLLATE NOCASE",
    )
    .bind(body.username.trim())
    .fetch_optional(&state.db)
    .await?;

    let (user_id, username, hash) = row
        .ok_or_else(|| ApiError::unauthorized("Invalid username or password"))?;

    if !password::verify_password(&body.password, &hash) {
        return Err(ApiError::unauthorized("Invalid username or password"));
    }

    Ok(Json(issue_session(&state, &user_id, &username).await?))
}

async fn issue_session(
    state: &SharedState,
    user_id: &str,
    username: &str,
) -> ApiResult<LoginResponse> {
    let token = middleware::generate_token();
    let token_hash = middleware::hash_token(&token);
    let now = chrono::Utc::now();
    let timeout = state.settings_snapshot().session_timeout_minutes.max(1);
    let expires = now + chrono::Duration::minutes(timeout as i64);

    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, created_at, expires_at, last_seen_at)
         VALUES (?1,?2,?3,?4,?3)",
    )
    .bind(&token_hash)
    .bind(user_id)
    .bind(now.to_rfc3339())
    .bind(expires.to_rfc3339())
    .execute(&state.db)
    .await?;

    // Opportunistic cleanup of expired sessions.
    let _ = sqlx::query("DELETE FROM sessions WHERE expires_at < ?1")
        .bind(now.to_rfc3339())
        .execute(&state.db)
        .await;

    tracing::info!(user = username, "session issued");
    Ok(LoginResponse {
        token,
        expires_at: expires.to_rfc3339(),
    })
}

/// POST /auth/logout — revoke the presented token.
pub async fn logout(State(state): State<SharedState>, req: Request) -> ApiResult<StatusCode> {
    if let Some(header) = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
    {
        if let Some(token) = header.strip_prefix("Bearer ") {
            let hash = middleware::hash_token(token.trim());
            let _ = sqlx::query("DELETE FROM sessions WHERE token_hash = ?1")
                .bind(hash)
                .execute(&state.db)
                .await;
        }
    }
    Ok(StatusCode::NO_CONTENT)
}

/// GET /auth/session — whoami (works even when requireAuth is off, as long
/// as a valid token is presented).
pub async fn session(
    State(state): State<SharedState>,
    req: Request,
) -> ApiResult<Json<SessionResponse>> {
    middleware::session_info(State(state), req).await
}

/// GET /health — liveness probe, always public.
pub async fn health() -> Json<HealthStatus> {
    Json(HealthStatus {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}
