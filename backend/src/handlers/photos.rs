//! Photo endpoints: list, albums, upload, content streaming.

use axum::{
    body::Body,
    extract::{Multipart, Path, Query, Request, State},
    http::{header, StatusCode},
    response::Response,
    Json,
};
use serde::Deserialize;
use tokio::io::AsyncWriteExt;
use tokio_util::io::ReaderStream;

use crate::{
    dto::{Album, Photo, UploadResult},
    errors::{ApiError, ApiResult},
    fs_store,
    photo_index,
    state::SharedState,
};

#[derive(Debug, Deserialize)]
pub struct PhotoListQuery {
    pub album: Option<String>,
}

fn row_to_photo(row: PhotoRow, base_url: &str) -> Photo {
    Photo {
        id: row.id.clone(),
        title: row.title,
        url: format!("{base_url}/api/v1/photos/{}/content", row.id),
        album_id: row.album_id,
        taken_at: row.taken_at,
        size_bytes: row.size_bytes.max(0) as u64,
        width: row.width.max(0) as u32,
        height: row.height.max(0) as u32,
        device: row.device,
        favorite: row.favorite != 0,
    }
}

#[derive(sqlx::FromRow)]
struct PhotoRow {
    id: String,
    album_id: String,
    title: String,
    taken_at: String,
    size_bytes: i64,
    width: i64,
    height: i64,
    device: String,
    favorite: i64,
}

const SQL_PHOTOS_BY_ALBUM: &str =
    "SELECT id, album_id, title, taken_at, size_bytes, width, height, device, favorite FROM photos WHERE album_id = ?1 ORDER BY taken_at DESC";
const SQL_PHOTOS_ALL: &str =
    "SELECT id, album_id, title, taken_at, size_bytes, width, height, device, favorite FROM photos ORDER BY taken_at DESC";

pub async fn list(
    State(state): State<SharedState>,
    Query(q): Query<PhotoListQuery>,
    req: Request,
) -> ApiResult<Json<Vec<Photo>>> {
    let rows: Vec<PhotoRow> = match &q.album {
        Some(album) if !album.is_empty() => {
            sqlx::query_as(SQL_PHOTOS_BY_ALBUM)
                .bind(album)
                .fetch_all(&state.db)
                .await?
        }
        _ => sqlx::query_as(SQL_PHOTOS_ALL).fetch_all(&state.db).await?,
    };

    let base = api_base(&req);
    Ok(Json(
        rows.into_iter().map(|r| row_to_photo(r, &base)).collect(),
    ))
}

fn api_base(req: &Request) -> String {
    let host = req
        .headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost");
    let proto = req
        .headers()
        .get("x-forwarded-proto")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("http");
    format!("{proto}://{host}")
}

pub async fn albums(
    State(state): State<SharedState>,
    req: Request,
) -> ApiResult<Json<Vec<Album>>> {
    #[derive(sqlx::FromRow)]
    struct Row {
        album_id: String,
        count: i64,
        cover_id: Option<String>,
    }
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT album_id, COUNT(*) AS count,
                (SELECT id FROM photos p2 WHERE p2.album_id = p.album_id ORDER BY taken_at DESC LIMIT 1) AS cover_id
         FROM photos p GROUP BY album_id ORDER BY count DESC",
    )
    .fetch_all(&state.db)
    .await?;

    let base = api_base(&req);
    Ok(Json(
        rows.into_iter()
            .map(|r| Album {
                id: r.album_id.clone(),
                name: photo_index::album_display_name(&r.album_id),
                count: r.count,
                cover_url: r
                    .cover_id
                    .map(|id| format!("{base}/api/v1/photos/{id}/content"))
                    .unwrap_or_default(),
            })
            .collect(),
    ))
}

/// POST /photos — multipart `files` field(s), stored under photos/.
pub async fn upload(
    State(state): State<SharedState>,
    mut multipart: Multipart,
) -> ApiResult<Json<UploadResult>> {
    let root = fs_store::ensure_root(&state.storage_root())?;
    let photos_dir = root.join("photos");
    tokio::fs::create_dir_all(&photos_dir).await?;

    let max = state.env.max_upload_bytes;
    let mut uploaded = 0usize;
    let mut rel_paths: Vec<String> = Vec::new();

    while let Some(mut field) = multipart.next_field().await? {
        if field.name() != Some("files") {
            continue;
        }
        let raw_name = field.file_name().unwrap_or("upload.bin").to_string();
        let name = fs_store::safe_filename(&raw_name)?;
        let final_name = fs_store::dedupe_name(&photos_dir, &name);
        let dest = photos_dir.join(&final_name);

        let mut file = tokio::fs::File::create(&dest).await?;
        let mut written: u64 = 0;
        let result = async {
            while let Some(chunk) = field.chunk().await? {
                written += chunk.len() as u64;
                if written > max {
                    return Err(ApiError::payload_too_large(format!(
                        "File exceeds the {} MiB upload limit",
                        max / (1024 * 1024)
                    )));
                }
                file.write_all(&chunk).await?;
            }
            file.flush().await?;
            Ok::<(), ApiError>(())
        }
        .await;

        if let Err(e) = result {
            drop(file);
            let _ = tokio::fs::remove_file(&dest).await;
            return Err(e);
        }

        uploaded += 1;
        rel_paths.push(format!("photos/{final_name}"));
    }

    if uploaded == 0 {
        return Err(ApiError::bad_request("No files were uploaded"));
    }

    photo_index::index_paths(&state, &rel_paths).await;
    state.photos_dirty.notify_one();

    // Notification (best-effort).
    let title = if uploaded == 1 { "Photo uploaded" } else { "Photos uploaded" };
    let body = format!("{uploaded} item(s) added to the library.");
    photo_index::notify(&state.db, title, &body, crate::dto::NotificationLevel::Success).await;

    Ok(Json(UploadResult { uploaded }))
}

/// GET /photos/{id}/content — stream the underlying file inline.
pub async fn content(
    State(state): State<SharedState>,
    Path(id): Path<String>,
) -> ApiResult<Response> {
    #[derive(sqlx::FromRow)]
    struct Row {
        rel_path: String,
    }
    let row: Option<Row> =
        sqlx::query_as("SELECT rel_path FROM photos WHERE id = ?1")
            .bind(&id)
            .fetch_optional(&state.db)
            .await?;
    let rel = row
        .ok_or_else(|| ApiError::not_found("Photo not found"))?
        .rel_path;

    let root = fs_store::ensure_root(&state.storage_root())?;
    let abs = fs_store::resolve_existing(&root, &rel)?;
    if !abs.is_file() {
        return Err(ApiError::not_found("Photo file missing"));
    }

    let file = tokio::fs::File::open(&abs).await?;
    let meta = file.metadata().await?;
    let mime = fs_store::mime_for_path(&abs);
    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);

    let name = abs
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("photo")
        .replace('"', "");
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CONTENT_LENGTH, meta.len().to_string())
        .header(header::CACHE_CONTROL, "public, max-age=3600")
        .header(
            header::CONTENT_DISPOSITION,
            format!("inline; filename=\"{name}\""),
        )
        .body(body)
        .map_err(|e| ApiError::internal(e.to_string()))
}
