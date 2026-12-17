//! Environment-based configuration.
//!
//! Database-backed settings live in `settings.rs`; this module only covers
//! process-level concerns (bind address, data directory, CORS, upload cap).

use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct EnvConfig {
    /// Bind address. Defaults to localhost — remote/LAN access must be
    /// opted into explicitly via `NEXSERV_HOST=0.0.0.0`.
    pub host: String,
    /// Port used for the initial bind (the `port` setting in the DB is
    /// applied after a restart).
    pub port: u16,
    /// Directory holding nexserv.db and other local state.
    pub data_dir: PathBuf,
    /// Directory containing the static Next.js export.
    pub web_dir: PathBuf,
    /// Comma-separated CORS origins allowed to call the API.
    pub cors_origins: Vec<String>,
    /// Maximum size of a single uploaded file.
    pub max_upload_bytes: u64,
    /// Optional bootstrap admin credentials (used only when no users exist).
    pub admin_user: Option<String>,
    pub admin_password: Option<String>,
    /// Internal: delay before rebinding after a self-restart.
    pub restart_delay_ms: u64,
    /// Remote-access hints surfaced by GET /network.
    pub remote_url: Option<String>,
    pub remote_tls: bool,
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn home_dir() -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home);
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        return PathBuf::from(home);
    }
    PathBuf::from(".")
}

/// Best-effort Android/Termux detection: ANDROID_ROOT is set by the
/// Android runtime, and /system/build.prop exists on-device.
pub fn is_android() -> bool {
    std::env::var_os("ANDROID_ROOT").is_some()
        || std::env::var_os("TERMUX_VERSION").is_some()
        || std::path::Path::new("/system/build.prop").exists()
}

impl EnvConfig {
    pub fn from_env() -> Self {
        let data_dir = std::env::var("NEXSERV_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| home_dir().join(".nexserv"));
        let web_dir = std::env::var("NEXSERV_WEB_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("..")
                    .join("out")
            });

        let cors_origins = env_or("NEXSERV_CORS_ORIGINS", "http://localhost:3000,http://127.0.0.1:3000")
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        let max_upload_bytes = std::env::var("NEXSERV_MAX_UPLOAD_BYTES")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(8 * 1024 * 1024 * 1024); // 8 GiB

        Self {
            host: env_or("NEXSERV_HOST", "127.0.0.1"),
            port: std::env::var("NEXSERV_PORT")
                .ok()
                .and_then(|v| v.parse::<u16>().ok())
                .unwrap_or(8443),
            data_dir,
            web_dir,
            cors_origins,
            max_upload_bytes,
            admin_user: std::env::var("NEXSERV_ADMIN_USER").ok(),
            admin_password: std::env::var("NEXSERV_ADMIN_PASSWORD").ok(),
            restart_delay_ms: std::env::var("NEXSERV_RESTART_DELAY_MS")
                .ok()
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0),
            remote_url: std::env::var("NEXSERV_REMOTE_URL").ok(),
            remote_tls: std::env::var("NEXSERV_REMOTE_TLS")
                .map(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
                .unwrap_or(false),
        }
    }

    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join("nexserv.db")
    }
}
