//! Safe filesystem access layer.
//!
//! Every API-driven path goes through `resolve()`, which:
//!   1. splits the request path on `/` and rejects `.`/`..` segments,
//!   2. rejects NUL, backslash and `:` (Windows drive/ADS safety),
//!   3. verifies the deepest existing ancestor canonicalizes inside the
//!      canonicalized storage root (symlink-escape protection).
//!
//! File ids are `"f_" + base64url(rel_path)` — stateless, URL-safe, and they
//! decode back to the same validated relative path.

use std::{
    fs,
    path::{Component, Path, PathBuf},
};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};

use crate::{
    dto::FileKind,
    errors::{ApiError, ApiResult},
};

pub const ID_PREFIX: &str = "f_";

/// Normalize a request path (`/` or `/a/b`) into validated segments.
pub fn segments(rel: &str) -> ApiResult<Vec<String>> {
    if rel.contains('\0') || rel.contains('\\') {
        return Err(ApiError::bad_request("Invalid path"));
    }
    let mut out = Vec::new();
    for seg in rel.split('/') {
        match seg {
            "" | "." => continue,
            ".." => return Err(ApiError::bad_request("Path traversal is not allowed")),
            s if s.contains(':') => {
                return Err(ApiError::bad_request("Invalid character in path segment"))
            }
            s => out.push(s.to_string()),
        }
    }
    Ok(out)
}

/// Canonicalize `root` (creating it if needed) and return both forms.
pub fn ensure_root(root: &Path) -> ApiResult<PathBuf> {
    fs::create_dir_all(root).map_err(|e| {
        ApiError::internal(format!("Cannot create storage root {}: {e}", root.display()))
    })?;
    Ok(root.canonicalize().unwrap_or_else(|_| root.to_path_buf()))
}

/// Resolve a request-relative path inside `root` (must already be
/// canonicalized via `ensure_root`). Returns the un-canonicalized join —
/// callers that touch the fs should use `resolve_existing` for targets.
pub fn resolve(root: &Path, rel: &str) -> ApiResult<PathBuf> {
    let segs = segments(rel)?;
    let mut cur = root.to_path_buf();
    for s in &segs {
        cur.push(s);
    }
    // Symlink-escape guard: canonicalize the deepest existing ancestor and
    // require it to stay inside the canonical root.
    let mut ancestor = cur.clone();
    loop {
        if ancestor.exists() {
            break;
        }
        if !ancestor.pop() {
            break;
        }
    }
    if ancestor.exists() {
        let canon = ancestor.canonicalize().map_err(|e| {
            ApiError::new(
                axum::http::StatusCode::FORBIDDEN,
                "FORBIDDEN",
                format!("Cannot resolve path: {e}"),
            )
        })?;
        if !canon.starts_with(root) {
            return Err(ApiError::new(
                axum::http::StatusCode::FORBIDDEN,
                "FORBIDDEN",
                "Path escapes the storage root",
            ));
        }
    }
    Ok(cur)
}

/// Like `resolve`, but requires the final path itself to exist and
/// canonicalizes it (use for download/delete targets).
pub fn resolve_existing(root: &Path, rel: &str) -> ApiResult<PathBuf> {
    let path = resolve(root, rel)?;
    let canon = path.canonicalize().map_err(|_| {
        ApiError::not_found("File or folder not found")
    })?;
    if !canon.starts_with(root) {
        return Err(ApiError::new(
            axum::http::StatusCode::FORBIDDEN,
            "FORBIDDEN",
            "Path escapes the storage root",
        ));
    }
    Ok(canon)
}

// ------------------------------------------------------------ file ids -----

pub fn file_id(rel_path: &str) -> String {
    format!("{}{}", ID_PREFIX, URL_SAFE_NO_PAD.encode(rel_path.as_bytes()))
}

/// Decode a `f_…` id back into a normalized `/`-joined relative path.
pub fn decode_file_id(id: &str) -> ApiResult<String> {
    let b64 = id
        .strip_prefix(ID_PREFIX)
        .ok_or_else(|| ApiError::bad_request("Malformed file id"))?;
    let raw = URL_SAFE_NO_PAD.decode(b64)?;
    let rel = String::from_utf8(raw).map_err(|_| ApiError::bad_request("Malformed file id"))?;
    // Re-validate through the same rules used for request paths.
    let segs = segments(&rel)?;
    if segs.is_empty() {
        return Err(ApiError::bad_request("File id points at the storage root"));
    }
    Ok(segs.join("/"))
}

// ------------------------------------------------------------ names --------

/// Sanitize an uploaded filename: strip any directory components and
/// reject names that are empty, dots-only, or contain control chars.
pub fn safe_filename(name: &str) -> ApiResult<String> {
    let base = name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(name)
        .trim();
    if base.is_empty()
        || base == "."
        || base == ".."
        || base.contains('\0')
        || base.contains(':')
        || base.chars().any(|c| c.is_control())
    {
        return Err(ApiError::bad_request("Invalid file name"));
    }
    Ok(base.to_string())
}

/// If `dir/name` already exists, return `name (n).ext` style variant.
pub fn dedupe_name(dir: &Path, name: &str) -> String {
    let candidate = dir.join(name);
    if !candidate.exists() {
        return name.to_string();
    }
    let p = Path::new(name);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or(name);
    let ext = p.extension().and_then(|s| s.to_str());
    for n in 1..1000u32 {
        let candidate_name = match ext {
            Some(e) => format!("{stem} ({n}).{e}"),
            None => format!("{stem} ({n})"),
        };
        if !dir.join(&candidate_name).exists() {
            return candidate_name;
        }
    }
    // Extremely unlikely; fall back to a uuid-suffixed name.
    match ext {
        Some(e) => format!("{stem}-{}.{e}", uuid::Uuid::new_v4().simple()),
        None => format!("{stem}-{}", uuid::Uuid::new_v4().simple()),
    }
}

// ------------------------------------------------------------- kinds -------

pub fn kind_for_path(path: &Path, is_dir: bool) -> FileKind {
    if is_dir {
        return FileKind::Folder;
    }
    kind_for_name(&path.file_name().and_then(|n| n.to_str()).unwrap_or(""))
}

pub fn kind_for_name(name: &str) -> FileKind {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        // Images
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "svg" | "ico" | "heic" | "heif"
        | "avif" | "tif" | "tiff" | "raw" | "cr2" | "nef" | "arw" => FileKind::Image,
        // Video
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "m4v" | "3gp" | "ts" | "flv" | "wmv" => {
            FileKind::Video
        }
        // Audio
        "mp3" | "wav" | "ogg" | "flac" | "aac" | "m4a" | "opus" | "wma" => FileKind::Audio,
        // Archives
        "zip" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "7z" | "rar" | "zst" | "iso" => {
            FileKind::Archive
        }
        // Documents
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "odt" | "ods" | "odp"
        | "epub" | "mobi" | "txt" | "rtf" | "md" | "csv" | "log" => FileKind::Document,
        // Code / config / data
        "rs" | "toml" | "json" | "yaml" | "yml" | "ini" | "cfg" | "conf" | "env"
        | "tsx" | "js" | "jsx" | "mjs" | "cjs" | "py" | "go" | "java" | "kt" | "swift"
        | "c" | "h" | "cpp" | "hpp" | "cs" | "rb" | "php" | "sh" | "bash" | "zsh" | "sql"
        | "html" | "css" | "scss" | "vue" | "svelte" | "xml" => FileKind::Code,
        _ => FileKind::Other,
    }
}

/// Whether a file extension is considered photo/video media for indexing.
pub fn is_media_name(name: &str) -> bool {
    matches!(
        kind_for_name(name),
        FileKind::Image | FileKind::Video
    )
}

// ------------------------------------------------------------- helpers -----

/// MIME type for serving a file, with a sane fallback.
pub fn mime_for_path(path: &Path) -> String {
    mime_guess::from_path(path)
        .first_or_octet_stream()
        .to_string()
}

/// RFC 3339 timestamp from `SystemTime`.
pub fn rfc3339_of(t: std::time::SystemTime) -> String {
    let dt: chrono::DateTime<chrono::Utc> = t.into();
    dt.to_rfc3339()
}

/// Total / free bytes of the filesystem containing `path`.
pub fn disk_usage(path: &Path) -> ApiResult<(u64, u64)> {
    let total = fs2::total_space(path)?;
    let free = fs2::free_space(path)?;
    Ok((total, free))
}

/// Count immediate children (bounded) for folder `itemCount`.
pub fn count_children(dir: &Path) -> u64 {
    const CAP: usize = 10_000;
    fs::read_dir(dir)
        .map(|rd| rd.take(CAP).filter(|e| e.is_ok()).count() as u64)
        .unwrap_or(0)
}

/// Ensure a path has no `..`/prefix components (used after joins for asserts).
#[allow(dead_code)]
pub fn is_within(root: &Path, path: &Path) -> bool {
    path.canonicalize()
        .map(|c| c.starts_with(root))
        .unwrap_or(false)
        && path.components().all(|c| !matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_reject_traversal() {
        assert!(segments("/a/../b").is_err());
        assert!(segments("../../etc").is_err());
        assert!(segments("a\\b").is_err());
        assert!(segments("C:/windows").is_err());
        assert!(segments("/photos/camera").is_ok());
    }

    #[test]
    fn file_id_roundtrip() {
        let rel = "photos/camera/IMG_0001.jpg";
        let id = file_id(rel);
        assert!(id.starts_with(ID_PREFIX));
        assert_eq!(decode_file_id(&id).unwrap(), rel);
    }

    #[test]
    fn decode_rejects_root() {
        let id = file_id("");
        // empty rel encodes fine but must be rejected on decode
        assert!(decode_file_id(&id).is_err());
    }

    #[test]
    fn safe_filename_strips_dirs() {
        assert_eq!(safe_filename("/etc/passwd").unwrap(), "passwd");
        assert_eq!(safe_filename("..\\evil.txt").unwrap(), "evil.txt");
        assert!(safe_filename("..").is_err());
        assert!(safe_filename("").is_err());
    }

    #[test]
    fn kind_classification() {
        assert_eq!(kind_for_name("a.jpg"), FileKind::Image);
        assert_eq!(kind_for_name("b.MP4"), FileKind::Video);
        assert_eq!(kind_for_name("c.zip"), FileKind::Archive);
        assert_eq!(kind_for_name("d.pdf"), FileKind::Document);
        assert_eq!(kind_for_name("e.rs"), FileKind::Code);
        assert_eq!(kind_for_name("f.bin"), FileKind::Other);
    }
}
