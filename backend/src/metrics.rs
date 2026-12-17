//! Metrics sampler + history persistence.
//!
//! A background task refreshes sysinfo every ~2 s (matching the dashboard's
//! live-metrics poll), computes network throughput from cumulative counters,
//! pushes a sample into the in-memory ring buffer, and persists cpu/ram to
//! SQLite at a coarser cadence for the performance chart.

use std::{sync::Arc, time::Duration};

use sqlx::SqlitePool;
use tokio::sync::Mutex;

use crate::state::SharedState;

const SAMPLE_INTERVAL: Duration = Duration::from_secs(2);
/// Persist granularity for the long-range chart (rows/day ≈ 5760).
const PERSIST_EVERY: u32 = 8; // every 8th sample ≈ 16 s

pub struct Sampler {
    pub probe: Mutex<crate::system_info::SysProbe>,
}

impl Sampler {
    pub fn new() -> Self {
        Self {
            probe: Mutex::new(crate::system_info::SysProbe::new()),
        }
    }
}

/// Spawn the sampler loop. Runs until the process exits.
pub fn spawn(state: SharedState, sampler: Arc<Sampler>) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(SAMPLE_INTERVAL);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut n: u32 = 0;
        loop {
            tick.tick().await;
            n = n.wrapping_add(1);
            if let Err(e) = sample_once(&state, &sampler, n).await {
                tracing::warn!(error = %e, "metrics sample failed");
            }
        }
    });
}

async fn sample_once(state: &SharedState, sampler: &Sampler, n: u32) -> Result<(), String> {
    let mut probe = sampler.probe.lock().await;

    let cpu = probe.cpu_percent().clamp(0.0, 100.0);
    let (ram_used, ram_total) = probe.memory();
    let ram_pct = if ram_total > 0 {
        (ram_used as f64 / ram_total as f64 * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };

    // Storage usage of the configured root.
    let storage_pct = {
        let root = state.storage_root();
        crate::fs_store::disk_usage(&root)
            .map(|(total, free)| {
                if total > 0 {
                    ((total - free) as f64 / total as f64 * 100.0).clamp(0.0, 100.0)
                } else {
                    0.0
                }
            })
            .unwrap_or(0.0)
    };

    // Network throughput from cumulative counters.
    let (rx, tx) = probe.net_totals();
    let now = std::time::Instant::now();
    let (up_rate, down_rate) = {
        let mut buf = state.metrics.lock().unwrap();
        let rates = match buf.prev_net {
            Some((prx, ptx, prev)) => {
                let dt = now.duration_since(prev).as_secs_f64().max(0.001);
                (
                    ((tx.saturating_sub(ptx)) as f64 / dt).max(0.0),
                    ((rx.saturating_sub(prx)) as f64 / dt).max(0.0),
                )
            }
            None => (0.0, 0.0),
        };
        buf.prev_net = Some((rx, tx, now));
        buf.ram_used = ram_used;
        buf.ram_total = ram_total;
        buf.push(cpu, ram_pct, storage_pct, rates.0, rates.1);
        rates
    };
    let _ = (up_rate, down_rate); // already pushed; kept for clarity

    // Persist at coarse cadence for the performance chart.
    if n % PERSIST_EVERY == 0 {
        let ts = chrono::Utc::now().to_rfc3339();
        if let Err(e) = sqlx::query(
            "INSERT INTO metric_samples (ts, cpu, ram) VALUES (?1, ?2, ?3)",
        )
        .bind(&ts)
        .bind(cpu)
        .bind(ram_pct)
        .execute(&state.db)
        .await
        {
            tracing::warn!(error = %e, "failed to persist metric sample");
        }
        // Opportunistic cleanup: keep ~8 days of samples.
        if n % (PERSIST_EVERY * 30) == 0 {
            let cutoff = (chrono::Utc::now() - chrono::Duration::days(8)).to_rfc3339();
            let _ = sqlx::query("DELETE FROM metric_samples WHERE ts < ?1")
                .bind(cutoff)
                .execute(&state.db)
                .await;
        }
    }

    Ok(())
}

// ------------------------------------------------------- performance query --

/// (window_seconds, target_points) per supported range.
fn range_config(range: &str) -> Option<(i64, usize)> {
    match range {
        "1h" => Some((3600, 60)),
        "6h" => Some((6 * 3600, 72)),
        "24h" => Some((24 * 3600, 96)),
        "7d" => Some((7 * 86400, 84)),
        _ => None,
    }
}

/// Load downsampled cpu/ram series for `GET /metrics/performance?range=`.
pub async fn performance(
    db: &SqlitePool,
    range: &str,
) -> Result<Vec<crate::dto::PerformancePoint>, sqlx::Error> {
    let (window_secs, points) = match range_config(range) {
        Some(cfg) => cfg,
        None => return Ok(Vec::new()),
    };
    let since = (chrono::Utc::now() - chrono::Duration::seconds(window_secs)).to_rfc3339();

    let rows: Vec<(String, f64, f64)> = sqlx::query_as(
        "SELECT ts, cpu, ram FROM metric_samples WHERE ts >= ?1 ORDER BY ts ASC",
    )
    .bind(&since)
    .fetch_all(db)
    .await?;

    if rows.is_empty() {
        return Ok(Vec::new());
    }

    // Bucket-average into `points` evenly spaced slots across the window.
    let now = chrono::Utc::now();
    let start = now - chrono::Duration::seconds(window_secs);
    let slot_secs = window_secs as f64 / points as f64;
    let mut buckets: Vec<(f64, f64, u32)> = vec![(0.0, 0.0, 0); points];

    for (ts, cpu, ram) in &rows {
        let t = chrono::DateTime::parse_from_rfc3339(ts)
            .map(|d| d.with_timezone(&chrono::Utc))
            .unwrap_or(now);
        let elapsed = (t - start).num_milliseconds() as f64 / 1000.0;
        let idx = ((elapsed / slot_secs) as usize).min(points - 1);
        let b = &mut buckets[idx];
        b.0 += cpu;
        b.1 += ram;
        b.2 += 1;
    }

    Ok(buckets
        .into_iter()
        .enumerate()
        .filter(|(_, (_, _, c))| *c > 0)
        .map(|(i, (csum, rsum, c))| {
            let ts = start + chrono::Duration::milliseconds((i as f64 * slot_secs * 1000.0) as i64);
            crate::dto::PerformancePoint {
                timestamp: ts.to_rfc3339(),
                cpu: (csum / c as f64 * 10.0).round() / 10.0,
                ram: (rsum / c as f64 * 10.0).round() / 10.0,
            }
        })
        .collect())
}
