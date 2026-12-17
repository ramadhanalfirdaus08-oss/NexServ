//! NexServ — personal cloud server for Android (Termux-friendly).
//!
//! Binds to localhost by default; set NEXSERV_HOST=0.0.0.0 for LAN access.

use std::{
    net::SocketAddr,
    sync::Arc,
    time::Duration,
};

use axum::serve;
use tokio::net::TcpListener;

use nexserv::{
    config::EnvConfig,
    db,
    routes,
    settings_store,
    state::{AppState, SharedState},
    system_info,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();

    let env = EnvConfig::from_env();
    if !env.web_dir.join("index.html").is_file() {
        tracing::warn!(
            web_dir = %env.web_dir.display(),
            "static frontend export is missing"
        );
    }
    if env.restart_delay_ms > 0 {
        tracing::info!(delay_ms = env.restart_delay_ms, "restart delay before bind");
        tokio::time::sleep(Duration::from_millis(env.restart_delay_ms)).await;
    }

    std::fs::create_dir_all(&env.data_dir)?;

    let db_path = env.db_path();
    let pool = db::connect(&db_path).await?;

    let hostname = system_info::hostname();
    db::seed(&pool, &env, &hostname).await?;

    // Settings: DB row wins; fill bootstrap defaults on first run.
    let mut settings = settings_store::load(&pool).await?;
    if settings.server_name.is_empty() {
        settings.server_name = hostname.clone();
    }
    if settings.storage_root.is_empty() {
        settings.storage_root = env
            .data_dir
            .join("storage")
            .to_string_lossy()
            .to_string();
    }
    if settings.port == 0 {
        settings.port = env.port;
    }
    settings_store::save(&pool, &settings).await?;

    // Ensure storage root exists.
    let storage_root = std::path::PathBuf::from(&settings.storage_root);
    std::fs::create_dir_all(&storage_root)?;

    let state: SharedState = Arc::new(AppState {
        db: pool,
        env: env.clone(),
        started_at: chrono::Utc::now(),
        bind_addr: std::sync::RwLock::new(None),
        settings: std::sync::RwLock::new(settings),
        metrics: std::sync::Mutex::new(Default::default()),
        storage_scan: std::sync::RwLock::new(None),
        login_attempts: std::sync::Mutex::new(Default::default()),
        public_ip: std::sync::Mutex::new(None),
        photos_dirty: tokio::sync::Notify::new(),
    });

    // Background tasks.
    let sampler = Arc::new(nexserv::metrics::Sampler::new());
    nexserv::metrics::spawn(state.clone(), sampler);
    nexserv::photo_index::spawn(state.clone());

    let router = routes::build_router(state.clone(), env.cors_origins.clone());

    let addr: SocketAddr = format!("{}:{}", env.host, env.port).parse()?;
    let listener = TcpListener::bind(addr).await?;
    let bound = listener.local_addr()?;
    *state.bind_addr.write().unwrap() = Some(bound);

    tracing::info!(
        addr = %bound,
        data_dir = %env.data_dir.display(),
        web_dir = %env.web_dir.display(),
        storage_root = %storage_root.display(),
        android = nexserv::config::is_android(),
        "nexserv listening"
    );

    let shutdown_state = state.clone();
    serve(listener, router.into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(shutdown_signal(shutdown_state))
        .await?;

    Ok(())
}

fn init_tracing() {
    use tracing_subscriber::{fmt, EnvFilter};
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("nexserv=info,tower_http=info"));
    fmt().with_env_filter(filter).init();
}

async fn shutdown_signal(_state: SharedState) {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("shutdown signal received");
}
