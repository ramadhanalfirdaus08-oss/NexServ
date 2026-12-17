//! End-to-end API tests: real SQLite (tempdir), real filesystem (tempdir),
//! real router — no mocks.

use std::{
    net::SocketAddr,
    path::PathBuf,
    sync::Arc,
};

use axum::{
    body::Body,
    extract::{connect_info::ConnectInfo, Request},
    http::{header, Method, StatusCode},
    middleware::Next,
};
use nexserv::{
    config::EnvConfig,
    db,
    routes,
    settings_store,
    state::AppState,
};
use tower::ServiceExt;

struct Fixture {
    state: Arc<AppState>,
    router: axum::Router,
    _tmp: tempfile::TempDir,
}

async fn fixture() -> Fixture {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("data");
    let storage_root = tmp.path().join("storage");
    std::fs::create_dir_all(&data_dir).unwrap();
    std::fs::create_dir_all(&storage_root).unwrap();

    let pool = db::connect(&data_dir.join("nexserv.db")).await.unwrap();
    let env = EnvConfig {
        host: "127.0.0.1".into(),
        port: 0,
        data_dir: data_dir.clone(),
        web_dir: tmp.path().join("web"),
        cors_origins: vec![],
        max_upload_bytes: 1024 * 1024,
        admin_user: None,
        admin_password: None,
        restart_delay_ms: 0,
        remote_url: None,
        remote_tls: false,
    };
    db::seed(&pool, &env, "testhost").await.unwrap();

    let mut settings = settings_store::load(&pool).await.unwrap();
    settings.storage_root = storage_root.to_string_lossy().to_string();
    settings_store::save(&pool, &settings).await.unwrap();

    let state = Arc::new(AppState {
        db: pool,
        env,
        started_at: chrono::Utc::now(),
        bind_addr: std::sync::RwLock::new(Some("127.0.0.1:0".parse::<SocketAddr>().unwrap())),
        settings: std::sync::RwLock::new(settings),
        metrics: std::sync::Mutex::new(Default::default()),
        storage_scan: std::sync::RwLock::new(None),
        login_attempts: std::sync::Mutex::new(Default::default()),
        public_ip: std::sync::Mutex::new(None),
        photos_dirty: tokio::sync::Notify::new(),
    });

    // Inject ConnectInfo like `into_make_service_with_connect_info` does in
    // production, so handlers that read the peer address work under oneshot.
    let router = routes::build_router(state.clone(), vec![]).layer(
        axum::middleware::from_fn(|mut req: Request, next: Next| async move {
            req.extensions_mut()
                .insert(ConnectInfo("127.0.0.1:50000".parse::<SocketAddr>().unwrap()));
            next.run(req).await
        }),
    );
    Fixture {
        state,
        router,
        _tmp: tmp,
    }
}

async fn call(
    router: &axum::Router,
    method: Method,
    uri: &str,
    body: Body,
    headers: &[(&str, &str)],
) -> (StatusCode, axum::body::Bytes) {
    let mut req = Request::builder().method(method).uri(uri);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let res = router
        .clone()
        .oneshot(req.body(body).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = axum::body::to_bytes(res.into_body(), 8 * 1024 * 1024)
        .await
        .unwrap();
    (status, bytes)
}

fn json_headers() -> Vec<(&'static str, &'static str)> {
    vec![("content-type", "application/json"), ("accept", "application/json")]
}

#[tokio::test]
async fn health_and_status() {
    let fx = fixture().await;
    let (s, b) = call(&fx.router, Method::GET, "/api/v1/health", Body::empty(), &[]).await;
    assert_eq!(s, StatusCode::OK);
    assert!(String::from_utf8_lossy(&b).contains("\"ok\""));

    let (s, b) = call(&fx.router, Method::GET, "/api/v1/server/status", Body::empty(), &[]).await;
    assert_eq!(s, StatusCode::OK);
    let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
    assert_eq!(v["state"], "online");
    assert_eq!(v["hostname"], "testhost");
    assert!(v["version"].as_str().unwrap().len() > 1);
    assert!(v["uptimeSeconds"].is_u64());
    assert!(v["startedAt"].is_string());
    assert!(v["port"].is_u64());
}

#[tokio::test]
async fn serves_exported_frontend_and_assets_without_intercepting_api() {
    let fx = fixture().await;
    std::fs::create_dir_all(fx.state.env.web_dir.join("files")).unwrap();
    std::fs::create_dir_all(fx.state.env.web_dir.join("_next/static")).unwrap();
    let root_rsc_dir = fx.state.env.web_dir.join("__next.!KGFwcCk");
    std::fs::create_dir_all(&root_rsc_dir).unwrap();
    let rsc_dir = fx
        .state
        .env
        .web_dir
        .join("files/__next.!KGFwcCk/files");
    std::fs::create_dir_all(&rsc_dir).unwrap();
    std::fs::write(
        fx.state.env.web_dir.join("index.html"),
        "<html>dashboard</html>",
    )
    .unwrap();
    std::fs::write(
        fx.state.env.web_dir.join("files/index.html"),
        "<html>files</html>",
    )
    .unwrap();
    std::fs::write(
        fx.state.env.web_dir.join("_next/static/app.js"),
        "window.nexserv = true;",
    )
    .unwrap();
    std::fs::write(root_rsc_dir.join("__PAGE__.txt"), "dashboard page payload").unwrap();
    std::fs::write(rsc_dir.join("__PAGE__.txt"), "files page payload").unwrap();

    let (status, body) = call(&fx.router, Method::GET, "/", Body::empty(), &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_ref(), b"<html>dashboard</html>");

    let (status, body) = call(&fx.router, Method::GET, "/files/", Body::empty(), &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_ref(), b"<html>files</html>");

    let (status, body) = call(
        &fx.router,
        Method::GET,
        "/_next/static/app.js",
        Body::empty(),
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_ref(), b"window.nexserv = true;");

    let (status, body) = call(
        &fx.router,
        Method::GET,
        "/__next.!KGFwcCk.__PAGE__.txt?_rsc=test",
        Body::empty(),
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_ref(), b"dashboard page payload");

    let response = fx
        .router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/files/__next.!KGFwcCk.files.__PAGE__.txt?_rsc=test")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "text/x-component"
    );
    let body = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .unwrap();
    assert_eq!(body.as_ref(), b"files page payload");

    let (status, _) = call(
        &fx.router,
        Method::GET,
        "/api/v1/server/status",
        Body::empty(),
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = call(
        &fx.router,
        Method::GET,
        "/api/v1/not-a-static-route",
        Body::empty(),
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn files_lifecycle() {
    let fx = fixture().await;

    // Empty root listing.
    let (s, b) = call(&fx.router, Method::GET, "/api/v1/files?path=/", Body::empty(), &[]).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(b.as_ref(), b"[]");

    // Create folder.
    let (s, b) = call(
        &fx.router,
        Method::POST,
        "/api/v1/files/folders",
        Body::from(r#"{"path":"/","name":"Docs"}"#),
        &json_headers(),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    let folder: serde_json::Value = serde_json::from_slice(&b).unwrap();
    assert_eq!(folder["name"], "Docs");
    assert_eq!(folder["kind"], "folder");
    let folder_id = folder["id"].as_str().unwrap().to_string();

    // Upload a file into it (multipart: path first, then files).
    let boundary = "testboundary123";
    let body = format!(
        "--{b}\r\nContent-Disposition: form-data; name=\"path\"\r\n\r\n/Docs\r\n\
         --{b}\r\nContent-Disposition: form-data; name=\"files\"; filename=\"hello.txt\"\r\n\
         Content-Type: text/plain\r\n\r\nhello nexserv\r\n--{b}--\r\n",
        b = boundary
    );
    let (s, b) = call(
        &fx.router,
        Method::POST,
        "/api/v1/files",
        Body::from(body),
        &[(
            "content-type",
            &format!("multipart/form-data; boundary={boundary}"),
        )],
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    let up: serde_json::Value = serde_json::from_slice(&b).unwrap();
    assert_eq!(up["uploaded"], 1);

    // Listing /Docs shows the file.
    let (s, b) = call(
        &fx.router,
        Method::GET,
        "/api/v1/files?path=/Docs",
        Body::empty(),
        &[],
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let list: serde_json::Value = serde_json::from_slice(&b).unwrap();
    let arr = list.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["name"], "hello.txt");
    assert_eq!(arr[0]["kind"], "document");
    let file_id = arr[0]["id"].as_str().unwrap().to_string();

    // Download it.
    let (s, b) = call(
        &fx.router,
        Method::GET,
        &format!("/api/v1/files/content?id={file_id}"),
        Body::empty(),
        &[],
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(b.as_ref(), b"hello nexserv");

    // Path traversal is rejected.
    let (s, _) = call(
        &fx.router,
        Method::GET,
        "/api/v1/files?path=/../../etc",
        Body::empty(),
        &[],
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    // Delete file then folder.
    let (s, _) = call(
        &fx.router,
        Method::DELETE,
        &format!("/api/v1/files/{file_id}"),
        Body::empty(),
        &[],
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);

    let (s, _) = call(
        &fx.router,
        Method::DELETE,
        &format!("/api/v1/files/{folder_id}"),
        Body::empty(),
        &[],
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn settings_patch_and_devices() {
    let fx = fixture().await;

    let (s, b) = call(&fx.router, Method::GET, "/api/v1/settings", Body::empty(), &[]).await;
    assert_eq!(s, StatusCode::OK);
    let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
    assert_eq!(v["port"], 8443);
    assert_eq!(v["requireAuth"], false);

    let (s, b) = call(
        &fx.router,
        Method::PATCH,
        "/api/v1/settings",
        Body::from(r#"{"port":9999,"serverName":"test-serv"}"#),
        &json_headers(),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
    assert_eq!(v["port"], 9999);
    assert_eq!(v["serverName"], "test-serv");

    // Invalid port rejected.
    let (s, _) = call(
        &fx.router,
        Method::PATCH,
        "/api/v1/settings",
        Body::from(r#"{"port":80}"#),
        &json_headers(),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    // Devices: host present.
    let (s, b) = call(&fx.router, Method::GET, "/api/v1/devices", Body::empty(), &[]).await;
    assert_eq!(s, StatusCode::OK);
    let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
    let arr = v.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["id"], "host");
    assert_eq!(arr[0]["isHost"], true);

    // Pair a device, then trust + heartbeat + delete.
    let (s, b) = call(
        &fx.router,
        Method::POST,
        "/api/v1/devices",
        Body::from(r#"{"name":"Test Phone","os":"Android 14","ipAddress":"192.168.1.50"}"#),
        &json_headers(),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{}", String::from_utf8_lossy(&b));
    let dev: serde_json::Value = serde_json::from_slice(&b).unwrap();
    let dev_id = dev["id"].as_str().unwrap().to_string();

    let (s, b) = call(
        &fx.router,
        Method::PATCH,
        &format!("/api/v1/devices/{dev_id}"),
        Body::from(r#"{"trusted":true}"#),
        &json_headers(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&b).unwrap()["trusted"], true);

    let (s, _) = call(
        &fx.router,
        Method::POST,
        &format!("/api/v1/devices/{dev_id}/heartbeat"),
        Body::empty(),
        &[],
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);

    // Host cannot be deleted.
    let (s, _) = call(
        &fx.router,
        Method::DELETE,
        "/api/v1/devices/host",
        Body::empty(),
        &[],
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn metrics_storage_network_photos_notifications() {
    let fx = fixture().await;

    for uri in [
        "/api/v1/metrics/live",
        "/api/v1/metrics/performance?range=1h",
        "/api/v1/storage",
        "/api/v1/network",
        "/api/v1/photos",
        "/api/v1/photos/albums",
        "/api/v1/notifications",
    ] {
        let (s, _) = call(&fx.router, Method::GET, uri, Body::empty(), &[]).await;
        assert_eq!(s, StatusCode::OK, "{uri} failed");
    }

    // metrics/live shape
    let (_, b) = call(&fx.router, Method::GET, "/api/v1/metrics/live", Body::empty(), &[]).await;
    let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
    for key in [
        "cpuPercent",
        "ramPercent",
        "ramUsedBytes",
        "ramTotalBytes",
        "storagePercent",
        "uploadBytesPerSec",
        "downloadBytesPerSec",
        "history",
        "sampledAt",
    ] {
        assert!(v.get(key).is_some(), "missing {key}");
    }
    assert!(v["history"]["cpu"].is_array());

    // storage shape
    let (_, b) = call(&fx.router, Method::GET, "/api/v1/storage", Body::empty(), &[]).await;
    let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
    assert!(v["totalBytes"].is_u64());
    assert!(v["categories"].is_array());

    // network shape
    let (_, b) = call(&fx.router, Method::GET, "/api/v1/network", Body::empty(), &[]).await;
    let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
    for key in [
        "status",
        "publicIp",
        "localIp",
        "gateway",
        "dns",
        "latencyMs",
        "interfaces",
        "remoteAccess",
        "openPorts",
        "totals",
    ] {
        assert!(v.get(key).is_some(), "missing {key}");
    }
    assert!(v["remoteAccess"]["enabled"].is_boolean());
}

#[tokio::test]
async fn auth_flow_enforced_when_enabled() {
    let fx = fixture().await;

    // First-run setup creates admin + returns token.
    let (s, b) = call(
        &fx.router,
        Method::POST,
        "/api/v1/auth/setup",
        Body::from(r#"{"username":"admin","password":"super-secret-1"}"#),
        &json_headers(),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{}", String::from_utf8_lossy(&b));
    let login: serde_json::Value = serde_json::from_slice(&b).unwrap();
    let token = login["token"].as_str().unwrap().to_string();
    assert!(token.starts_with("ns_"));

    // Setup is one-shot.
    let (s, _) = call(
        &fx.router,
        Method::POST,
        "/api/v1/auth/setup",
        Body::from(r#"{"username":"other","password":"super-secret-2"}"#),
        &json_headers(),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    // Enable requireAuth.
    let (s, _) = call(
        &fx.router,
        Method::PATCH,
        "/api/v1/settings",
        Body::from(r#"{"requireAuth":true}"#),
        &json_headers(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    // Unauthenticated request → 401 with contract error shape.
    let (s, b) = call(&fx.router, Method::GET, "/api/v1/server/status", Body::empty(), &[]).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let err: serde_json::Value = serde_json::from_slice(&b).unwrap();
    assert!(err["error"]["code"].is_string());
    assert!(err["error"]["message"].is_string());

    // Public routes still work.
    let (s, _) = call(&fx.router, Method::GET, "/api/v1/health", Body::empty(), &[]).await;
    assert_eq!(s, StatusCode::OK);

    // Wrong password → 401.
    let (s, _) = call(
        &fx.router,
        Method::POST,
        "/api/v1/auth/login",
        Body::from(r#"{"username":"admin","password":"wrong-password"}"#),
        &json_headers(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    // Right password → new token; then authed request works.
    let (s, b) = call(
        &fx.router,
        Method::POST,
        "/api/v1/auth/login",
        Body::from(r#"{"username":"admin","password":"super-secret-1"}"#),
        &json_headers(),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let token2 = serde_json::from_slice::<serde_json::Value>(&b).unwrap()["token"]
        .as_str()
        .unwrap()
        .to_string();

    let (s, _) = call(
        &fx.router,
        Method::GET,
        "/api/v1/server/status",
        Body::empty(),
        &[(header::AUTHORIZATION.as_str(), &format!("Bearer {token2}"))],
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    // Logout revokes.
    let (s, _) = call(
        &fx.router,
        Method::POST,
        "/api/v1/auth/logout",
        Body::empty(),
        &[(header::AUTHORIZATION.as_str(), &format!("Bearer {token2}"))],
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = call(
        &fx.router,
        Method::GET,
        "/api/v1/server/status",
        Body::empty(),
        &[(header::AUTHORIZATION.as_str(), &format!("Bearer {token2}"))],
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);

    // First token still valid (separate session).
    let (s, _) = call(
        &fx.router,
        Method::GET,
        "/api/v1/server/status",
        Body::empty(),
        &[(header::AUTHORIZATION.as_str(), &format!("Bearer {token}"))],
    )
    .await;
    assert_eq!(s, StatusCode::OK);
}

#[tokio::test]
async fn photo_upload_and_index() {
    let fx = fixture().await;
    let storage = PathBuf::from(&fx.state.settings_snapshot().storage_root);

    // Minimal valid PNG (1x1) header + IHDR.
    let png: Vec<u8> = vec![
        0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, // sig
        0x00, 0x00, 0x00, 0x0d, b'I', b'H', b'D', b'R', // IHDR len+type
        0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, // 1x1
        0x08, 0x06, 0x00, 0x00, 0x00, // bit depth etc (crc ignored by parser)
    ];

    let boundary = "photob";
    let mut body: Vec<u8> = Vec::new();
    body.extend_from_slice(
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"files\"; filename=\"pixel.png\"\r\nContent-Type: image/png\r\n\r\n").as_bytes(),
    );
    body.extend_from_slice(&png);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

    let (s, b) = call(
        &fx.router,
        Method::POST,
        "/api/v1/photos",
        Body::from(body),
        &[(
            "content-type",
            &format!("multipart/form-data; boundary={boundary}"),
        )],
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{}", String::from_utf8_lossy(&b));
    assert!(storage.join("photos/pixel.png").exists());

    // Photo is indexed and listable.
    let (s, b) = call(&fx.router, Method::GET, "/api/v1/photos", Body::empty(), &[]).await;
    assert_eq!(s, StatusCode::OK);
    let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
    let arr = v.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["title"], "pixel");
    assert_eq!(arr[0]["width"], 1);
    assert_eq!(arr[0]["height"], 1);
    assert_eq!(arr[0]["albumId"], "camera");
    let photo_id = arr[0]["id"].as_str().unwrap().to_string();
    let url = arr[0]["url"].as_str().unwrap().to_string();
    assert!(url.contains(&format!("/api/v1/photos/{photo_id}/content")));

    // Content endpoint streams the file.
    let path_and_query = url.split("://").nth(1).unwrap();
    let (host, p) = path_and_query.split_once('/').unwrap();
    let uri = format!("/{p}");
    let _ = host;
    let (s, b) = call(&fx.router, Method::GET, &uri, Body::empty(), &[]).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(&b[..8], &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);

    // Albums endpoint lists the camera album.
    let (s, b) = call(&fx.router, Method::GET, "/api/v1/photos/albums", Body::empty(), &[]).await;
    assert_eq!(s, StatusCode::OK);
    let v: serde_json::Value = serde_json::from_slice(&b).unwrap();
    let arr = v.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["id"], "camera");
    assert_eq!(arr[0]["count"], 1);
    assert!(arr[0]["coverUrl"].as_str().unwrap().contains("/content"));
}
