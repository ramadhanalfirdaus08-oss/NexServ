//! Device endpoints: list, patch (trust), delete, pair, heartbeat.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    dto::{Device, DeviceCreate, DevicePatch, DeviceStatus, DeviceType},
    errors::{ApiError, ApiResult},
    state::SharedState,
};

#[derive(sqlx::FromRow)]
struct DeviceRow {
    id: String,
    name: String,
    device_type: String,
    os: String,
    ip_address: String,
    last_seen_at: String,
    transferred_bytes: i64,
    trusted: i64,
    is_host: i64,
}

fn parse_type(s: &str) -> DeviceType {
    match s {
        "laptop" => DeviceType::Laptop,
        "desktop" => DeviceType::Desktop,
        "tablet" => DeviceType::Tablet,
        "tv" => DeviceType::Tv,
        _ => DeviceType::Phone,
    }
}

/// online < 5 min, idle < 6 h, else offline. Host is always online.
fn status_for(last_seen: &str, is_host: bool) -> DeviceStatus {
    if is_host {
        return DeviceStatus::Online;
    }
    let then = chrono::DateTime::parse_from_rfc3339(last_seen)
        .map(|d| d.with_timezone(&chrono::Utc))
        .unwrap_or_else(|_| chrono::Utc::now() - chrono::Duration::days(365));
    let age = chrono::Utc::now().signed_duration_since(then);
    if age < chrono::Duration::minutes(5) {
        DeviceStatus::Online
    } else if age < chrono::Duration::hours(6) {
        DeviceStatus::Idle
    } else {
        DeviceStatus::Offline
    }
}

fn row_to_device(r: DeviceRow) -> Device {
    let is_host = r.is_host != 0;
    Device {
        id: r.id.clone(),
        name: r.name,
        device_type: parse_type(&r.device_type),
        os: r.os,
        ip_address: r.ip_address,
        status: status_for(&r.last_seen_at, is_host),
        last_seen: r.last_seen_at,
        transferred_bytes: r.transferred_bytes.max(0) as u64,
        trusted: r.trusted != 0,
        is_host: is_host.then_some(true),
    }
}

const DEVICE_COLS: &str =
    "id, name, type AS device_type, os, ip_address, last_seen_at, transferred_bytes, trusted, is_host";

pub async fn list(State(state): State<SharedState>) -> ApiResult<Json<Vec<Device>>> {
    let sql = format!("SELECT {DEVICE_COLS} FROM devices ORDER BY is_host DESC, name ASC");
    let rows: Vec<DeviceRow> = sqlx::query_as(&sql).fetch_all(&state.db).await?;
    Ok(Json(rows.into_iter().map(row_to_device).collect()))
}

pub async fn patch(
    State(state): State<SharedState>,
    Path(id): Path<String>,
    Json(req): Json<DevicePatch>,
) -> ApiResult<Json<Device>> {
    let Some(trusted) = req.trusted else {
        return Err(ApiError::bad_request("Nothing to update"));
    };
    let res = sqlx::query("UPDATE devices SET trusted = ?1 WHERE id = ?2")
        .bind(trusted as i64)
        .bind(&id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(ApiError::not_found("Device not found"));
    }
    let sql = format!("SELECT {DEVICE_COLS} FROM devices WHERE id = ?1");
    let row: DeviceRow = sqlx::query_as(&sql).bind(&id).fetch_one(&state.db).await?;
    Ok(Json(row_to_device(row)))
}

pub async fn remove(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    let is_host: Option<i64> =
        sqlx::query_scalar("SELECT is_host FROM devices WHERE id = ?1")
            .bind(&id)
            .fetch_optional(&state.db)
            .await?;
    match is_host {
        None => return Err(ApiError::not_found("Device not found")),
        Some(1) => {
            return Err(ApiError::bad_request(
                "The host device cannot be removed",
            ))
        }
        _ => {}
    }
    sqlx::query("DELETE FROM devices WHERE id = ?1")
        .bind(&id)
        .execute(&state.db)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// POST /devices — register a new paired device (extra endpoint, not used
/// by the current dashboard but needed for real multi-device setups).
pub async fn create(
    State(state): State<SharedState>,
    Json(req): Json<DeviceCreate>,
) -> ApiResult<(StatusCode, Json<Device>)> {
    if !state.settings_snapshot().allow_new_devices {
        return Err(ApiError::forbidden("New device pairing is disabled"));
    }
    let name = req.name.trim();
    if name.is_empty() || name.len() > 64 {
        return Err(ApiError::bad_request("Device name must be 1-64 characters"));
    }
    let id = format!("d_{}", Uuid::new_v4().simple());
    let now = chrono::Utc::now().to_rfc3339();
    let dtype = req.device_type.unwrap_or_default();
    let dtype_str = serde_json::to_value(dtype)
        .ok()
        .and_then(|v| v.as_str().map(|s| s.to_string()))
        .unwrap_or_else(|| "phone".to_string());

    sqlx::query(
        "INSERT INTO devices (id, name, type, os, ip_address, last_seen_at, transferred_bytes, trusted, is_host, created_at)
         VALUES (?1,?2,?3,?4,?5,?6,0,0,0,?6)",
    )
    .bind(&id)
    .bind(name)
    .bind(&dtype_str)
    .bind(req.os.unwrap_or_default())
    .bind(req.ip_address.unwrap_or_default())
    .bind(&now)
    .execute(&state.db)
    .await?;

    let sql = format!("SELECT {DEVICE_COLS} FROM devices WHERE id = ?1");
    let row: DeviceRow = sqlx::query_as(&sql).bind(&id).fetch_one(&state.db).await?;

    crate::photo_index::notify(
        &state.db,
        "New device paired",
        &format!("{name} registered with NexServ."),
        crate::dto::NotificationLevel::Info,
    )
    .await;

    Ok((StatusCode::CREATED, Json(row_to_device(row))))
}

/// POST /devices/{id}/heartbeat — clients ping this to stay "online".
pub async fn heartbeat(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    let res = sqlx::query("UPDATE devices SET last_seen_at = ?1 WHERE id = ?2")
        .bind(chrono::Utc::now().to_rfc3339())
        .bind(&id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(ApiError::not_found("Device not found"));
    }
    Ok(StatusCode::NO_CONTENT)
}
