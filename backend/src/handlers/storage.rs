//! GET /storage — filesystem usage + per-category byte totals.

use axum::{extract::State, Json};

use crate::{
    dto::{StorageCategory, StorageCategoryId, StorageSummary},
    errors::ApiResult,
    fs_store,
    photo_index,
    state::{SharedState, STORAGE_SCAN_TTL},
};

const CATEGORY_DEFS: [(StorageCategoryId, &str); 5] = [
    (StorageCategoryId::Photos, "Photos"),
    (StorageCategoryId::Videos, "Videos"),
    (StorageCategoryId::Documents, "Documents"),
    (StorageCategoryId::Apps, "Apps & other data"),
    (StorageCategoryId::Other, "Other"),
];

pub async fn summary(State(state): State<SharedState>) -> ApiResult<Json<StorageSummary>> {
    let root = state.storage_root();
    let canon = fs_store::ensure_root(&root)?;

    let (total, free) = fs_store::disk_usage(&canon)?;
    let used = total.saturating_sub(free);

    // Category scan: serve cache when fresh; otherwise compute inline
    // (first call may walk a large tree — spawn_blocking keeps the
    // runtime responsive).
    let cats = {
        let cached = state.storage_scan.read().unwrap().clone();
        let fresh = cached
            .as_ref()
            .map(|s| s.scanned_at.elapsed() < STORAGE_SCAN_TTL)
            .unwrap_or(false);
        if fresh {
            cached.unwrap().categories
        } else {
            let root_clone = canon.clone();
            let result = tokio::task::spawn_blocking(move || photo_index::scan_storage_bytes(&root_clone))
                .await
                .unwrap_or([0; 5]);
            *state.storage_scan.write().unwrap() = Some(crate::state::StorageScan {
                categories: result,
                scanned_at: std::time::Instant::now(),
            });
            result
        }
    };

    let categories = CATEGORY_DEFS
        .iter()
        .enumerate()
        .map(|(i, (id, label))| StorageCategory {
            id: *id,
            label: (*label).to_string(),
            bytes: cats[i],
        })
        .collect();

    Ok(Json(StorageSummary {
        total_bytes: total,
        used_bytes: used,
        free_bytes: free,
        categories,
    }))
}
