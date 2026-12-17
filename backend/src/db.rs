//! SQLite access: pool setup, migrations, bootstrap seeds.

use std::path::Path;

use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
    SqlitePool,
};
use uuid::Uuid;

use crate::{config::EnvConfig, dto::NotificationLevel, errors::ApiResult};

pub async fn connect(db_path: &Path) -> ApiResult<SqlitePool> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            crate::errors::ApiError::internal(format!("Cannot create data dir: {e}"))
        })?;
    }

    let opts = SqliteConnectOptions::new()
        .filename(db_path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true)
        .busy_timeout(std::time::Duration::from_secs(10));

    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(opts)
        .await
        .map_err(|e| crate::errors::ApiError::internal(format!("Cannot open database: {e}")))?;

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| crate::errors::ApiError::internal(format!("Migration failed: {e}")))?;

    Ok(pool)
}

/// First-run seeds: welcome notification, host device, optional admin user.
pub async fn seed(pool: &SqlitePool, env: &EnvConfig, hostname: &str) -> ApiResult<()> {
    let now = chrono::Utc::now().to_rfc3339();

    // Welcome notification (only once).
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM notifications")
        .fetch_one(pool)
        .await?;
    if count == 0 {
        sqlx::query(
            "INSERT INTO notifications (id, title, body, level, read, created_at)
             VALUES (?1, ?2, ?3, ?4, 0, ?5)",
        )
        .bind(format!("n_{}", Uuid::new_v4().simple()))
        .bind("Welcome to NexServ")
        .bind("Your personal cloud server is running. Open Settings to configure storage and security.")
        .bind(NotificationLevel::Info.to_string())
        .bind(&now)
        .execute(pool)
        .await?;
    }

    // Host device entry.
    let host_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM devices WHERE is_host = 1")
        .fetch_one(pool)
        .await?;
    if host_count == 0 {
        sqlx::query(
            "INSERT INTO devices (id, name, type, os, ip_address, last_seen_at, transferred_bytes, trusted, is_host, created_at)
             VALUES ('host', ?1, 'phone', ?2, '', ?3, 0, 1, 1, ?3)",
        )
        .bind(hostname)
        .bind(env_os_string())
        .bind(&now)
        .execute(pool)
        .await?;
    }

    // Optional admin bootstrap via environment (only when no users exist).
    if let (Some(user), Some(pass)) = (&env.admin_user, &env.admin_password) {
        let users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(pool)
            .await?;
        if users == 0 {
            let hash = crate::auth::password::hash_password(pass)?;
            sqlx::query(
                "INSERT INTO users (id, username, password_hash, created_at) VALUES (?1, ?2, ?3, ?4)",
            )
            .bind(format!("u_{}", Uuid::new_v4().simple()))
            .bind(user)
            .bind(hash)
            .bind(&now)
            .execute(pool)
            .await?;
            tracing::info!("admin user created from environment credentials");
        }
    }

    Ok(())
}

fn env_os_string() -> String {
    #[cfg(target_os = "android")]
    {
        "Android".to_string()
    }
    #[cfg(not(target_os = "android"))]
    {
        sysinfo::System::os_version()
            .map(|v| format!("{} {}", sysinfo::System::name().unwrap_or_default(), v))
            .unwrap_or_else(|| "unknown".to_string())
    }
}
