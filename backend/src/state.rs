//! Shared application state.

use std::{
    collections::{HashMap, VecDeque},
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex, RwLock},
    time::{Duration, Instant},
};

use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use tokio::sync::Notify;

use crate::{config::EnvConfig, dto::ServerSettings};

/// Number of samples kept for the live-metrics sparklines (matches the
/// ~2 s frontend refresh cadence → ~64 s of history).
pub const HISTORY_LEN: usize = 32;

#[derive(Debug, Default)]
pub struct MetricsBuffer {
    pub cpu: VecDeque<f64>,
    pub ram: VecDeque<f64>,
    pub storage: VecDeque<f64>,
    pub upload: VecDeque<f64>,
    pub download: VecDeque<f64>,
    /// Previous cumulative network counters for rate computation.
    pub prev_net: Option<(u64, u64, Instant)>,
    /// Latest absolute memory counters for `ramUsedBytes`/`ramTotalBytes`.
    pub ram_used: u64,
    pub ram_total: u64,
}

impl MetricsBuffer {
    pub(crate) fn push(&mut self, cpu: f64, ram: f64, storage: f64, up: f64, down: f64) {
        for (queue, value) in [
            (&mut self.cpu, cpu),
            (&mut self.ram, ram),
            (&mut self.storage, storage),
            (&mut self.upload, up),
            (&mut self.download, down),
        ] {
            if queue.len() >= HISTORY_LEN {
                queue.pop_front();
            }
            queue.push_back(value);
        }
    }
}

#[derive(Debug, Clone)]
pub struct StorageScan {
    pub categories: [u64; 5], // photos, videos, documents, apps, other
    pub scanned_at: Instant,
}

pub struct AppState {
    pub db: SqlitePool,
    pub env: EnvConfig,
    pub started_at: DateTime<Utc>,
    /// Socket address the HTTP listener actually bound to.
    pub bind_addr: RwLock<Option<SocketAddr>>,
    /// Cached server settings (DB is the source of truth; PATCH updates both).
    pub settings: RwLock<ServerSettings>,
    /// Live metrics ring buffer, updated by the sampler task.
    pub metrics: Mutex<MetricsBuffer>,
    /// Cached storage-category byte totals.
    pub storage_scan: RwLock<Option<StorageScan>>,
    /// Login rate limiter: ip -> timestamps of recent attempts.
    pub login_attempts: Mutex<HashMap<String, VecDeque<Instant>>>,
    /// Cached public IP (value, fetched_at).
    pub public_ip: Mutex<Option<(String, Instant)>>,
    /// Wakes the photo indexer after uploads.
    pub photos_dirty: Notify,
}

impl AppState {
    pub fn storage_root(&self) -> PathBuf {
        PathBuf::from(&self.settings.read().unwrap().storage_root)
    }

    pub fn settings_snapshot(&self) -> ServerSettings {
        self.settings.read().unwrap().clone()
    }
}

pub type SharedState = Arc<AppState>;

/// How stale the storage-category cache may be before a rescan is triggered.
pub const STORAGE_SCAN_TTL: Duration = Duration::from_secs(120);
