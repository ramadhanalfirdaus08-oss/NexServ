//! Persistence + caching for `ServerSettings` (single JSON row in SQLite).

use serde_json::Value;
use sqlx::SqlitePool;

use crate::{
    dto::ServerSettings,
    errors::{ApiError, ApiResult},
};

const KEY: &str = "server";

pub async fn load(pool: &SqlitePool) -> ApiResult<ServerSettings> {
    let row: Option<(String,)> = sqlx::query_as("SELECT value FROM settings WHERE key = ?1")
        .bind(KEY)
        .fetch_optional(pool)
        .await?;
    match row {
        Some((json,)) => serde_json::from_str(&json)
            .map_err(|e| ApiError::internal(format!("Corrupt settings row: {e}"))),
        None => Ok(ServerSettings::default()),
    }
}

pub async fn save(pool: &SqlitePool, settings: &ServerSettings) -> ApiResult<()> {
    let json = serde_json::to_string(settings)
        .map_err(|e| ApiError::internal(format!("Cannot serialize settings: {e}")))?;
    sqlx::query(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
    )
    .bind(KEY)
    .bind(json)
    .execute(pool)
    .await?;
    Ok(())
}

/// Apply a partial PATCH payload (whitelisted keys only) and persist.
pub async fn patch(pool: &SqlitePool, patch: Value) -> ApiResult<ServerSettings> {
    let mut current = load(pool).await?;
    let obj = patch.as_object().ok_or_else(|| ApiError::bad_request("PATCH body must be a JSON object"))?;
    current
        .apply_patch(obj)
        .map_err(ApiError::bad_request)?;
    save(pool, &current).await?;
    Ok(current)
}
