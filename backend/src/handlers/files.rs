//! File-manager endpoints: browse, upload, mkdir, delete, download.
//!
//! `FileEntry.id` is `"f_" + base64url(relative/path)`. `FileEntry.path` is
//! the parent directory as shown in the UI breadcrumb (`/` or `/a/b`).

use std::path::Path;

use axum::{
    body::Body,
    extract::{Multipart, Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use tokio::io::AsyncWriteExt;
use tokio_util::io::ReaderStream;

use crate::{
    dto::{CreateFolderRequest, FileEntry, UploadResult},
    errors::{ApiError, ApiResult},
    fs_store,
    state::SharedState,
};

fn default_list_path() -> String {
    "/".to_string()
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    #[serde(default = "default_list_path")]
    pub path: String,
}

#[derive(Debug, Deserialize)]
pub struct ContentQuery {
    pub id: String,
}

fn dir_url(path: &str) -> String {
    if path.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", path.trim_matches('/'))
    }
}

fn entry_for(dir_url_path: &str, name: &str, abs: &Path, is_dir: bool, rel_path: &str) -> FileEntry {
    let meta = std::fs::metadata(abs).ok();
    let modified = meta
        .as_ref()
        .and_then(|m| m.modified().ok())
        .map(fs_store::rfc3339_of)
        .unwrap_or_else(|| chrono::Utc::now().to_rfc3339());
    let item_count = if is_dir {
        Some(fs_store::count_children(abs))
    } else {
        None
    };
    FileEntry {
        id: fs_store::file_id(rel_path),
        name: name.to_string(),
        kind: fs_store::kind_for_path(abs, is_dir),
        path: dir_url_path.to_string(),
        size_bytes: if is_dir { 0 } else { meta.map(|m| m.len()).unwrap_or(0) },
        modified_at: modified,
        item_count,
    }
}

pub async fn list(
    State(state): State<SharedState>,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<Vec<FileEntry>>> {
    let root = fs_store::ensure_root(&state.storage_root())?;
    let dir = fs_store::resolve(&root, &q.path)?;

    if !dir.is_dir() {
        return Err(ApiError::not_found("Directory not found"));
    }

    // Directory portion of each entry's relative path (no trailing slash).
    let dir_rel = q.path.trim_matches('/').to_string();
    let parent_url = dir_url(&q.path);

    let entries = tokio::task::spawn_blocking(move || -> ApiResult<Vec<FileEntry>> {
        let mut out = Vec::new();
        for e in std::fs::read_dir(&dir)? {
            let e = e?;
            let name = match e.file_name().into_string() {
                Ok(n) => n,
                Err(_) => continue, // non-UTF8 names are hidden from the API
            };
            let ft = e.file_type()?;
            let is_dir = ft.is_dir();
            let abs = e.path();
            let rel = if dir_rel.is_empty() {
                name.clone()
            } else {
                format!("{dir_rel}/{name}")
            };
            out.push(entry_for(&parent_url, &name, &abs, is_dir, &rel));
        }
        out.sort_by(|a, b| {
            (a.kind != crate::dto::FileKind::Folder)
                .cmp(&(b.kind != crate::dto::FileKind::Folder))
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        Ok(out)
    })
    .await
    .map_err(|e| ApiError::internal(format!("directory read failed: {e}")))??;

    Ok(Json(entries))
}

/// POST /files — multipart: `path` field + `files` fields.
pub async fn upload(
    State(state): State<SharedState>,
    mut multipart: Multipart,
) -> ApiResult<Json<UploadResult>> {
    let root = fs_store::ensure_root(&state.storage_root())?;

    // The `path` field may arrive before or after files; buffer file fields
    // is not possible for huge uploads, so we require `path` first — the
    // dashboard always appends it first. To be tolerant we also accept it
    // anywhere by spilling early file fields to a temp name? Keep it simple:
    // read fields in order; `path` must precede `files`.
    let mut target_dir: Option<String> = None;
    let max = state.env.max_upload_bytes;
    let mut uploaded = 0usize;

    while let Some(mut field) = multipart.next_field().await? {
        match field.name() {
            Some("path") => {
                let bytes = field.bytes().await?;
                target_dir = Some(String::from_utf8_lossy(&bytes).to_string());
            }
            Some("files") => {
                let Some(dir_rel) = target_dir.clone() else {
                    return Err(ApiError::bad_request(
                        "The `path` field must precede `files` in the multipart body",
                    ));
                };
                let dir = fs_store::resolve(&root, &dir_rel)?;
                if !dir.is_dir() {
                    return Err(ApiError::not_found("Target directory not found"));
                }
                let raw_name = field.file_name().unwrap_or("upload.bin").to_string();
                let name = fs_store::safe_filename(&raw_name)?;
                let final_name = fs_store::dedupe_name(&dir, &name);
                let dest = dir.join(&final_name);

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
            }
            _ => continue,
        }
    }

    if uploaded == 0 {
        return Err(ApiError::bad_request("No files were uploaded"));
    }
    Ok(Json(UploadResult { uploaded }))
}

/// POST /files/folders — `{path, name}` → create directory.
pub async fn mkdir(
    State(state): State<SharedState>,
    Json(req): Json<CreateFolderRequest>,
) -> ApiResult<Json<FileEntry>> {
    let root = fs_store::ensure_root(&state.storage_root())?;
    let parent = fs_store::resolve(&root, &req.path)?;
    if !parent.is_dir() {
        return Err(ApiError::not_found("Parent directory not found"));
    }
    let name = fs_store::safe_filename(&req.name)?;
    let dest = parent.join(&name);
    if dest.exists() {
        return Err(ApiError::conflict("A file or folder with that name already exists"));
    }
    tokio::fs::create_dir(&dest).await?;

    let rel = format!(
        "{}/{}",
        req.path.trim_matches('/'),
        name
    )
    .trim_start_matches('/')
    .to_string();
    let rel = if rel.is_empty() { name.clone() } else { rel };

    Ok(Json(FileEntry {
        id: fs_store::file_id(&rel),
        name,
        kind: crate::dto::FileKind::Folder,
        path: dir_url(&req.path),
        size_bytes: 0,
        modified_at: chrono::Utc::now().to_rfc3339(),
        item_count: Some(0),
    }))
}

/// DELETE /files/{id} — id encodes the storage-relative path.
pub async fn remove(
    State(state): State<SharedState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> ApiResult<impl IntoResponse> {
    let rel = fs_store::decode_file_id(&id)?;
    let root = fs_store::ensure_root(&state.storage_root())?;
    let abs = fs_store::resolve_existing(&root, &rel)?;

    // Never allow deleting the storage root itself.
    if abs == root {
        return Err(ApiError::bad_request("Cannot delete the storage root"));
    }

    let is_dir = abs.is_dir();
    let result = if is_dir {
        tokio::fs::remove_dir_all(&abs).await
    } else {
        tokio::fs::remove_file(&abs).await
    };
    match result {
        Ok(()) => {
            // If a photo was deleted through the file manager, clean the index.
            if rel.starts_with("photos/") {
                let _ = sqlx::query("DELETE FROM photos WHERE rel_path = ?1")
                    .bind(&rel)
                    .execute(&state.db)
                    .await;
                state.photos_dirty.notify_one();
            }
            Ok(StatusCode::NO_CONTENT)
        }
        Err(e) => Err(ApiError::from(e)),
    }
}

/// GET /files/content?id=… — download a file as an attachment.
pub async fn content(
    State(state): State<SharedState>,
    Query(q): Query<ContentQuery>,
) -> ApiResult<Response> {
    let rel = fs_store::decode_file_id(&q.id)?;
    let root = fs_store::ensure_root(&state.storage_root())?;
    let abs = fs_store::resolve_existing(&root, &rel)?;
    if !abs.is_file() {
        return Err(ApiError::not_found("Not a file"));
    }
    let file = tokio::fs::File::open(&abs).await?;
    let meta = file.metadata().await?;
    let mime = fs_store::mime_for_path(&abs);
    let name = abs
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("download")
        .replace('"', "");

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CONTENT_LENGTH, meta.len().to_string())
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{name}\""),
        )
        .body(Body::from_stream(ReaderStream::new(file)))
        .map_err(|e| ApiError::internal(e.to_string()))
}
