//! GET /metrics/live and GET /metrics/performance?range=…

use axum::{
    extract::{Query, State},
    Json,
};
use serde::Deserialize;

use crate::{
    dto::{LiveMetrics, MetricHistory, PerformancePoint},
    errors::ApiResult,
    metrics,
    state::SharedState,
};

#[derive(Debug, Deserialize)]
pub struct PerformanceQuery {
    #[serde(default = "default_range")]
    pub range: String,
}

fn default_range() -> String {
    "24h".to_string()
}

pub async fn live(State(state): State<SharedState>) -> ApiResult<Json<LiveMetrics>> {
    let buf = state.metrics.lock().unwrap();
    let history = MetricHistory {
        cpu: buf.cpu.iter().copied().collect(),
        ram: buf.ram.iter().copied().collect(),
        storage: buf.storage.iter().copied().collect(),
        upload: buf.upload.iter().copied().collect(),
        download: buf.download.iter().copied().collect(),
    };
    let last = |q: &std::collections::VecDeque<f64>| q.back().copied().unwrap_or(0.0);

    Ok(Json(LiveMetrics {
        cpu_percent: round1(last(&buf.cpu)),
        ram_percent: round1(last(&buf.ram)),
        ram_used_bytes: buf.ram_used,
        ram_total_bytes: buf.ram_total,
        storage_percent: round1(last(&buf.storage)),
        upload_bytes_per_sec: round1(last(&buf.upload)),
        download_bytes_per_sec: round1(last(&buf.download)),
        history,
        sampled_at: chrono::Utc::now().to_rfc3339(),
    }))
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

pub async fn performance(
    State(state): State<SharedState>,
    Query(q): Query<PerformanceQuery>,
) -> ApiResult<Json<Vec<PerformancePoint>>> {
    let points = metrics::performance(&state.db, &q.range).await?;
    Ok(Json(points))
}
