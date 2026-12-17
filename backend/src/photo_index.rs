//! Photo library indexing.
//!
//! Photos live under `{storage_root}/photos/`. The first-level directory
//! name becomes the album id (`camera` for files directly in `photos/`).
//! A background task keeps the SQLite `photos` table in sync with the
//! filesystem; uploads trigger an incremental index via `photos_dirty`.

use std::{
    collections::{HashMap, HashSet},
    fs,
    io::Read,
    path::Path,
    time::Duration,
};

use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use walkdir::WalkDir;
use uuid::Uuid;

use crate::{
    dto::NotificationLevel,
    errors::ApiResult,
    fs_store,
    state::SharedState,
};

/// Max recursion depth inside the photos tree.
const MAX_DEPTH: usize = 8;

/// Deterministic photo id derived from the storage-relative path.
pub fn photo_id(rel_path: &str) -> String {
    let hash = Sha256::digest(rel_path.as_bytes());
    format!("ph_{}", hex::encode(&hash[..12]))
}

/// `photos/camera/x.jpg` → album `camera`; `photos/x.jpg` → `camera`.
pub fn album_for(rel_to_photos: &str) -> String {
    let first = rel_to_photos.split('/').next().unwrap_or("");
    if first.is_empty() || !rel_to_photos.contains('/') {
        "camera".to_string()
    } else {
        slugify(first)
    }
}

fn slugify(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let s = s.trim_matches('_').to_string();
    if s.is_empty() {
        "album".to_string()
    } else {
        s
    }
}

/// Prettify an album id for display (`city_walks` → `City walks`).
pub fn album_display_name(id: &str) -> String {
    let spaced = id.replace('_', " ").replace('-', " ");
    let mut chars = spaced.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => spaced,
    }
}

fn title_for(file_name: &str) -> String {
    let stem = Path::new(file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(file_name);
    // Turn "IMG_20240101_123456" into something readable-ish; keep it honest.
    stem.replace('_', " ")
}

// ------------------------------------------------------- image dimensions --

/// Read pixel dimensions from common image headers without decoding.
/// Returns (width, height) or None for unsupported/corrupt files.
pub fn image_dimensions(path: &Path) -> Option<(u32, u32)> {
    let mut f = fs::File::open(path).ok()?;
    let mut head = [0u8; 64 * 1024];
    let n = f.read(&mut head).ok()?;
    let b = &head[..n];

    // PNG: 8-byte sig + IHDR
    if b.len() > 24 && b[..8] == [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a] {
        let w = u32::from_be_bytes([b[16], b[17], b[18], b[19]]);
        let h = u32::from_be_bytes([b[20], b[21], b[22], b[23]]);
        return (w > 0 && h > 0).then_some((w, h));
    }
    // GIF
    if b.len() > 10 && (&b[..6] == b"GIF87a" || &b[..6] == b"GIF89a") {
        let w = u16::from_le_bytes([b[6], b[7]]) as u32;
        let h = u16::from_le_bytes([b[8], b[9]]) as u32;
        return (w > 0 && h > 0).then_some((w, h));
    }
    // BMP
    if b.len() > 26 && &b[..2] == b"BM" {
        let w = i32::from_le_bytes([b[18], b[19], b[20], b[21]]).unsigned_abs();
        let h = i32::from_le_bytes([b[22], b[23], b[24], b[25]]).unsigned_abs();
        return (w > 0 && h > 0).then_some((w, h));
    }
    // JPEG: walk segments to SOF0-SOF15
    if b.len() > 4 && b[0] == 0xFF && b[1] == 0xD8 {
        let mut i = 2;
        while i + 9 < b.len() {
            if b[i] != 0xFF {
                i += 1;
                continue;
            }
            let marker = b[i + 1];
            // SOF markers (exclude DHT C4, JPG C8, DAC CC)
            if (0xC0..=0xCF).contains(&marker) && ![0xC4, 0xC8, 0xCC].contains(&marker) {
                let h = u16::from_be_bytes([b[i + 5], b[i + 6]]) as u32;
                let w = u16::from_be_bytes([b[i + 7], b[i + 8]]) as u32;
                return (w > 0 && h > 0).then_some((w, h));
            }
            if i + 4 > b.len() {
                break;
            }
            let seg_len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
            if seg_len < 2 {
                break;
            }
            i += 2 + seg_len;
        }
        return None;
    }
    // WebP: RIFF....WEBP + VP8 / VP8L / VP8X
    if b.len() > 30 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        match &b[12..16] {
            b"VP8 " => {
                // lossy: dims at offset 26-29 (14-bit)
                let w = u16::from_le_bytes([b[26], b[27]]) & 0x3fff;
                let h = u16::from_le_bytes([b[28], b[29]]) & 0x3fff;
                return Some((w as u32, h as u32));
            }
            b"VP8L" => {
                if b.len() > 25 {
                    let bits = u32::from_le_bytes([b[21], b[22], b[23], b[24]]);
                    let w = (bits & 0x3fff) + 1;
                    let h = ((bits >> 14) & 0x3fff) + 1;
                    return Some((w, h));
                }
            }
            b"VP8X" => {
                if b.len() > 30 {
                    let w = (u32::from_le_bytes([b[24], b[25], b[26], 0]) & 0x00ff_ffff) + 1;
                    let h = (u32::from_le_bytes([b[27], b[28], b[29], 0]) & 0x00ff_ffff) + 1;
                    return Some((w, h));
                }
            }
            _ => {}
        }
    }
    None
}

// ------------------------------------------------------------ indexing -----

struct IndexedPhoto {
    id: String,
    album_id: String,
    title: String,
    rel_path: String,
    size_bytes: u64,
    width: u32,
    height: u32,
    taken_at: String,
    file_mtime: i64,
}

async fn load_index(pool: &SqlitePool) -> HashMap<String, (String, i64, i64)> {
    // rel_path -> (id, size_bytes, file_mtime)
    let rows: Vec<(String, String, i64, i64)> =
        sqlx::query_as("SELECT rel_path, id, size_bytes, file_mtime FROM photos")
            .fetch_all(pool)
            .await
            .unwrap_or_default();
    rows.into_iter()
        .map(|(p, id, s, m)| (p, (id, s, m)))
        .collect()
}

/// Scan the photos directory and reconcile the DB. Returns number of
/// photos currently indexed.
pub async fn rescan(state: &SharedState) -> ApiResult<usize> {
    let root = fs_store::ensure_root(&state.storage_root())?;
    let photos_root = root.join("photos");
    if !photos_root.is_dir() {
        return Ok(0);
    }

    let pool = state.db.clone();
    let photos_root_buf = photos_root.clone();
    let root_buf = root.clone();

    // Walk + stat on the blocking pool.
    let found = tokio::task::spawn_blocking(move || -> Vec<IndexedPhoto> {
        let mut out = Vec::new();
        let walker = WalkDir::new(&photos_root_buf)
            .max_depth(MAX_DEPTH)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| {
                // Skip hidden dirs and the thumbs cache dir.
                !(e.file_type().is_dir()
                    && e.file_name()
                        .to_string_lossy()
                        .starts_with('.'))
            });
        for entry in walker.flatten() {
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            let name = match path.file_name().and_then(|n| n.to_str()) {
                Some(n) => n,
                None => continue,
            };
            if !fs_store::is_media_name(name) {
                continue;
            }
            let rel_to_root = match path.strip_prefix(&root_buf) {
                Ok(r) => r.to_string_lossy().replace('\\', "/"),
                Err(_) => continue,
            };
            let rel_to_photos = match path.strip_prefix(&photos_root_buf) {
                Ok(r) => r.to_string_lossy().replace('\\', "/"),
                Err(_) => continue,
            };

            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };
            let size = meta.len();
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);

            let (width, height) = if fs_store::kind_for_name(name) == crate::dto::FileKind::Image {
                image_dimensions(path).unwrap_or((0, 0))
            } else {
                (0, 0)
            };

            out.push(IndexedPhoto {
                id: photo_id(&rel_to_root),
                album_id: album_for(&rel_to_photos),
                title: title_for(name),
                rel_path: rel_to_root,
                size_bytes: size,
                width,
                height,
                taken_at: fs_store::rfc3339_of(meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH)),
                file_mtime: mtime,
            });
        }
        out
    })
    .await
    .map_err(|e| crate::errors::ApiError::internal(format!("photo scan failed: {e}")))?;

    // Reconcile: upsert new/changed, delete vanished.
    let existing = load_index(&pool).await;
    let mut seen: HashSet<String> = HashSet::with_capacity(found.len());
    let mut upserts = 0usize;

    for p in &found {
        seen.insert(p.rel_path.clone());
        let unchanged = existing
            .get(&p.rel_path)
            .map(|(_, size, mtime)| *size == p.size_bytes as i64 && *mtime == p.file_mtime)
            .unwrap_or(false);
        if unchanged {
            continue;
        }
        let res = sqlx::query(
            "INSERT INTO photos (id, album_id, title, rel_path, size_bytes, width, height, taken_at, device, favorite, file_mtime, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,'',0,?9,?10)
             ON CONFLICT(rel_path) DO UPDATE SET
               id=excluded.id, album_id=excluded.album_id, title=excluded.title,
               size_bytes=excluded.size_bytes, width=excluded.width, height=excluded.height,
               taken_at=excluded.taken_at, file_mtime=excluded.file_mtime",
        )
        .bind(&p.id)
        .bind(&p.album_id)
        .bind(&p.title)
        .bind(&p.rel_path)
        .bind(p.size_bytes as i64)
        .bind(p.width as i64)
        .bind(p.height as i64)
        .bind(&p.taken_at)
        .bind(p.file_mtime)
        .bind(chrono::Utc::now().to_rfc3339())
        .execute(&pool)
        .await;
        match res {
            Ok(_) => upserts += 1,
            Err(e) => tracing::warn!(error = %e, path = %p.rel_path, "photo upsert failed"),
        }
    }

    // Remove rows whose files disappeared.
    let stale: Vec<String> = existing
        .keys()
        .filter(|k| !seen.contains(*k))
        .cloned()
        .collect();
    if !stale.is_empty() {
        for rel in &stale {
            let _ = sqlx::query("DELETE FROM photos WHERE rel_path = ?1")
                .bind(rel)
                .execute(&pool)
                .await;
        }
    }

    if upserts > 0 {
        tracing::info!(indexed = found.len(), changed = upserts, "photo index updated");
    }
    Ok(found.len())
}

/// Index a set of freshly-uploaded files (paths relative to storage root).
pub async fn index_paths(state: &SharedState, rel_paths: &[String]) {
    let root = match fs_store::ensure_root(&state.storage_root()) {
        Ok(r) => r,
        Err(_) => return,
    };
    let photos_root = root.join("photos");
    let pool = state.db.clone();
    for rel in rel_paths {
        let abs = match fs_store::resolve(&root, rel) {
            Ok(p) => p,
            Err(_) => continue,
        };
        let rel_to_photos = match abs.strip_prefix(&photos_root) {
            Ok(r) => r.to_string_lossy().replace('\\', "/"),
            Err(_) => continue, // not under photos/
        };
        let name = match abs.file_name().and_then(|n| n.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        if !fs_store::is_media_name(&name) {
            continue;
        }
        let meta = match fs::metadata(&abs) {
            Ok(m) => m,
            Err(_) => continue,
        };
        let (width, height) = if fs_store::kind_for_name(&name) == crate::dto::FileKind::Image {
            image_dimensions(&abs).unwrap_or((0, 0))
        } else {
            (0, 0)
        };
        let p = IndexedPhoto {
            id: photo_id(rel),
            album_id: album_for(&rel_to_photos),
            title: title_for(&name),
            rel_path: rel.to_string(),
            size_bytes: meta.len(),
            width,
            height,
            taken_at: fs_store::rfc3339_of(
                meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH),
            ),
            file_mtime: meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0),
        };
        let _ = sqlx::query(
            "INSERT INTO photos (id, album_id, title, rel_path, size_bytes, width, height, taken_at, device, favorite, file_mtime, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,'',0,?9,?10)
             ON CONFLICT(rel_path) DO UPDATE SET
               id=excluded.id, album_id=excluded.album_id, title=excluded.title,
               size_bytes=excluded.size_bytes, width=excluded.width, height=excluded.height,
               taken_at=excluded.taken_at, file_mtime=excluded.file_mtime",
        )
        .bind(&p.id)
        .bind(&p.album_id)
        .bind(&p.title)
        .bind(&p.rel_path)
        .bind(p.size_bytes as i64)
        .bind(p.width as i64)
        .bind(p.height as i64)
        .bind(&p.taken_at)
        .bind(p.file_mtime)
        .bind(chrono::Utc::now().to_rfc3339())
        .execute(&pool)
        .await;
    }
}

/// Periodic + on-demand indexer loop.
pub fn spawn(state: SharedState) {
    tokio::spawn(async move {
        // Initial scan shortly after boot.
        tokio::time::sleep(Duration::from_secs(2)).await;
        match rescan(&state).await {
            Ok(n) => tracing::info!(photos = n, "initial photo index complete"),
            Err(e) => tracing::warn!(error = %e, "initial photo index failed"),
        }

        let mut interval = tokio::time::interval(Duration::from_secs(120));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = interval.tick() => {}
                _ = state.photos_dirty.notified() => {}
            }
            // `Notify` keeps at most one permit, so bursts of upload
            // notifications already coalesce into a single rescan.
            if !state.settings_snapshot().auto_backup_photos {
                continue;
            }
            if let Err(e) = rescan(&state).await {
                tracing::warn!(error = %e, "photo rescan failed");
            }
        }
    });
}

/// Storage-category classification for the /storage endpoint.
pub fn classify_for_storage(name: &str) -> usize {
    match fs_store::kind_for_name(name) {
        crate::dto::FileKind::Image => 0,   // photos
        crate::dto::FileKind::Video => 1,   // videos
        crate::dto::FileKind::Document => 2, // documents
        crate::dto::FileKind::Archive | crate::dto::FileKind::Code => 3, // apps & other data
        _ => 4,                             // other
    }
}

/// Walk the storage root and sum bytes per category (blocking).
pub fn scan_storage_bytes(root: &Path) -> [u64; 5] {
    let mut cats = [0u64; 5];
    for entry in WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .flatten()
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy();
        let idx = classify_for_storage(&name);
        cats[idx] = cats[idx].saturating_add(entry.metadata().map(|m| m.len()).unwrap_or(0));
    }
    cats
}

/// Push a notification row (fire-and-forget helper for services).
pub async fn notify(
    pool: &SqlitePool,
    title: &str,
    body: &str,
    level: NotificationLevel,
) {
    let id = format!("n_{}", Uuid::new_v4().simple());
    let now = chrono::Utc::now().to_rfc3339();
    let _ = sqlx::query(
        "INSERT INTO notifications (id, title, body, level, read, created_at) VALUES (?1,?2,?3,?4,0,?5)",
    )
    .bind(id)
    .bind(title)
    .bind(body)
    .bind(level.to_string())
    .bind(now)
    .execute(pool)
    .await;
}
