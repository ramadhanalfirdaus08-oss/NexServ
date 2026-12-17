//! Session-token auth middleware.
//!
//! Behaviour:
//!   - `requireAuth = false` (default): all requests pass; a valid Bearer
//!     token is still recognised for future device tracking.
//!   - `requireAuth = true`: every `/api/v1` route except `/auth/*` and
//!     `/health` requires `Authorization: Bearer <token>` bound to a
//!     non-expired session. Tokens are 256-bit random; only their SHA-256
//!     is stored in SQLite.

use std::time::Duration;

use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};

use crate::{
    dto::SessionInfo,
    errors::ApiError,
    state::SharedState,
};

pub const TOKEN_PREFIX: &str = "ns_";
/// Rate limit for credential endpoints: attempts per IP per minute.
const LOGIN_RATE_LIMIT: usize = 10;
const RATE_WINDOW: Duration = Duration::from_secs(60);

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: String,
    pub username: String,
    pub expires_at: DateTime<Utc>,
}

pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

pub fn generate_token() -> String {
    use rand::RngCore;
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    format!("{TOKEN_PREFIX}{}", hex::encode(bytes))
}

/// Paths that never require a session.
fn is_public_path(path: &str) -> bool {
    path.ends_with("/health") || path.contains("/auth/")
}

/// Extract the Bearer token as an owned `String`. `Request` is `Send` but
/// not `Sync`, so it must never be borrowed across `.await` — always copy
/// the credential out first.
pub fn bearer_token(req: &Request) -> Option<String> {
    let header = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)?
        .to_str()
        .ok()?;
    let token = header.strip_prefix("Bearer ")?.trim();
    if token.is_empty() {
        None
    } else {
        Some(token.to_string())
    }
}

/// Sliding session check: returns the user when the token is valid.
pub async fn authenticate(state: &SharedState, token: Option<&str>) -> Option<AuthUser> {
    let token = token?;
    let hash = hash_token(token);
    let row: Option<(String, String, String, Option<String>)> = sqlx::query_as(
        "SELECT s.user_id, u.username, s.expires_at, s.last_seen_at
         FROM sessions s JOIN users u ON u.id = s.user_id
         WHERE s.token_hash = ?1",
    )
    .bind(&hash)
    .fetch_optional(&state.db)
    .await
    .ok()?;

    let (user_id, username, expires_at, last_seen) = row?;
    let expires: DateTime<Utc> = DateTime::parse_from_rfc3339(&expires_at)
        .ok()?
        .with_timezone(&Utc);
    if expires < Utc::now() {
        return None;
    }

    // Throttled last_seen update (at most once per minute).
    let stale = last_seen
        .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
        .map(|d| Utc::now().signed_duration_since(d.with_timezone(&Utc)) > chrono::Duration::minutes(1))
        .unwrap_or(true);
    if stale {
        let now = Utc::now().to_rfc3339();
        let _ = sqlx::query("UPDATE sessions SET last_seen_at = ?1 WHERE token_hash = ?2")
            .bind(now)
            .bind(&hash)
            .execute(&state.db)
            .await;
    }

    Some(AuthUser {
        user_id,
        username,
        expires_at: expires,
    })
}

/// Axum middleware enforcing `requireAuth` when enabled.
pub async fn require_auth_middleware(
    State(state): State<SharedState>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();
    if is_public_path(&path) {
        return next.run(req).await;
    }
    if !state.settings_snapshot().require_auth {
        return next.run(req).await;
    }
    let token = bearer_token(&req);
    match authenticate(&state, token.as_deref()).await {
        Some(user) => {
            let mut req = req;
            req.extensions_mut().insert(user);
            next.run(req).await
        }
        None => ApiError::unauthorized("Authentication required").into_response(),
    }
}

/// Extractor for handlers that need the authenticated user (only reachable
/// when requireAuth is on; returns 401 otherwise).
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionResponse {
    pub authenticated: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<SessionInfo>,
}

pub async fn session_info(
    axum::extract::State(state): axum::extract::State<SharedState>,
    req: axum::extract::Request,
) -> Result<Json<SessionResponse>, ApiError> {
    let token = bearer_token(&req);
    match authenticate(&state, token.as_deref()).await {
        Some(u) => Ok(Json(SessionResponse {
            authenticated: true,
            user: Some(SessionInfo {
                username: u.username,
                expires_at: u.expires_at.to_rfc3339(),
            }),
        })),
        None => Ok(Json(SessionResponse {
            authenticated: false,
            user: None,
        })),
    }
}

// --------------------------------------------------------- rate limiting ---

/// Returns Err(429) when the IP exceeded the credential-attempt budget.
pub fn check_login_rate(state: &SharedState, ip: &str) -> Result<(), ApiError> {
    let mut map = state.login_attempts.lock().unwrap();
    let queue = map.entry(ip.to_string()).or_default();
    let now = std::time::Instant::now();
    while let Some(front) = queue.front() {
        if now.duration_since(*front) > RATE_WINDOW {
            queue.pop_front();
        } else {
            break;
        }
    }
    if queue.len() >= LOGIN_RATE_LIMIT {
        return Err(ApiError::new(
            StatusCode::TOO_MANY_REQUESTS,
            "RATE_LIMITED",
            "Too many attempts, try again later",
        ));
    }
    queue.push_back(now);
    Ok(())
}
