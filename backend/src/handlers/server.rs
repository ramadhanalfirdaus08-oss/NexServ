//! GET /server/status and POST /server/restart.

use std::process::Command;

use axum::{extract::State, http::StatusCode, Json};

use crate::{
    dto::{ServerState, ServerStatus},
    errors::ApiResult,
    state::SharedState,
    system_info,
};

pub async fn status(State(state): State<SharedState>) -> ApiResult<Json<ServerStatus>> {
    // Degraded when the storage root is unreachable or the DB is unhealthy.
    let storage_ok = state.storage_root().is_dir();
    let db_ok = sqlx::query("SELECT 1")
        .fetch_one(&state.db)
        .await
        .is_ok();
    let server_state = if storage_ok && db_ok {
        ServerState::Online
    } else {
        ServerState::Degraded
    };

    // Hostname comes from the seeded host-device row (falls back to the OS
    // hostname when the row is missing).
    let hostname = sqlx::query_scalar::<_, String>(
        "SELECT name FROM devices WHERE is_host = 1 LIMIT 1",
    )
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten()
    .filter(|s| !s.is_empty())
    .unwrap_or_else(system_info::hostname);

    let props = system_info::android_props();
    let (battery_percent, charging) = system_info::battery()
        .map(|(p, c)| (Some(p), c))
        .unwrap_or((None, false));

    // Copy the bound address out — the RwLock guard must not live across .await.
    let bind = *state.bind_addr.read().unwrap();
    let (local_address, port) = match bind {
        Some(addr) => {
            let ip = if addr.ip().is_unspecified() {
                // Pick a real interface address for display.
                crate::network_info::collect(&state)
                    .await
                    .map(|n| n.local_ip)
                    .unwrap_or_else(|_| addr.ip().to_string())
            } else {
                addr.ip().to_string()
            };
            (ip, addr.port())
        }
        None => (String::new(), state.env.port),
    };

    Ok(Json(ServerStatus {
        state: server_state,
        hostname,
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: system_info::uptime_seconds(),
        started_at: state.started_at.to_rfc3339(),
        local_address,
        port,
        android_version: system_info::android_version_string().or_else(|| {
            if props.release.is_none() {
                Some(system_info::os_version_string())
            } else {
                None
            }
        }),
        device_model: system_info::device_model_string(),
        battery_percent,
        charging,
        temperature_c: system_info::temperature_c(),
    }))
}

/// Restart by re-executing the current binary. The child sleeps
/// `restart_delay_ms` before binding so the parent can release the port.
/// External supervisors (Termux script loop, systemd) see a normal exit.
pub async fn restart(State(state): State<SharedState>) -> ApiResult<StatusCode> {
    let exe = std::env::current_exe()
        .map_err(|e| crate::errors::ApiError::internal(format!("Cannot locate exe: {e}")))?;

    // Rebuild args without our internal delay flag (both `--flag=value`
    // and `--flag value` forms).
    let raw: Vec<String> = std::env::args_os()
        .skip(1)
        .filter_map(|a| a.into_string().ok())
        .collect();
    let mut args: Vec<String> = Vec::with_capacity(raw.len() + 2);
    let mut i = 0;
    while i < raw.len() {
        let a = &raw[i];
        if a == "--restart-delay-ms" {
            i += 2; // skip flag + value
            continue;
        }
        if a.starts_with("--restart-delay-ms=") {
            i += 1;
            continue;
        }
        args.push(a.clone());
        i += 1;
    }
    args.push("--restart-delay-ms".to_string());
    args.push("800".to_string());

    let child = Command::new(&exe).args(&args).spawn();
    match child {
        Ok(_) => {
            tracing::info!("restart: spawned successor process");
            // Let the response flush before exiting.
            let state = state.clone();
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(400)).await;
                tracing::info!("restart: exiting for successor");
                // Flush tracing then exit.
                let _ = state;
                std::process::exit(0);
            });
            Ok(StatusCode::ACCEPTED)
        }
        Err(e) => Err(crate::errors::ApiError::internal(format!(
            "Cannot spawn successor process: {e}"
        ))),
    }
}
