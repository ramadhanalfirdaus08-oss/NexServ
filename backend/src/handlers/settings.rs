//! GET /settings and PATCH /settings.

use axum::{extract::State, Json};

use crate::{dto::ServerSettings, errors::ApiResult, state::SharedState};

pub async fn get(State(state): State<SharedState>) -> Json<ServerSettings> {
    Json(state.settings_snapshot())
}

pub async fn patch(
    State(state): State<SharedState>,
    Json(patch): Json<serde_json::Value>,
) -> ApiResult<Json<ServerSettings>> {
    let updated = crate::settings_store::patch(&state.db, patch).await?;
    // Refresh the in-memory cache so auth/storage-root/etc. apply live.
    *state.settings.write().unwrap() = updated.clone();
    tracing::info!(
        port = updated.port,
        storage_root = %updated.storage_root,
        require_auth = updated.require_auth,
        "settings updated"
    );
    Ok(Json(updated))
}
