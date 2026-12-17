# NexServ Backend

Rust + Axum backend for the NexServ personal cloud dashboard. Designed to
run on Android 8.0+ via Termux (no root) and on regular Linux/macOS/Windows.

## Quick start (dev machine)

```bash
pnpm install
pnpm build                 # exports frontend to ./out
cd backend
cargo run
# → http://127.0.0.1:8443/
```

Axum serves the static Next.js export at `/` and its exported page and asset
paths; `/api/v1/*` remains the JSON API. The frontend calls the same origin in
production, while `pnpm dev` uses sample data unless
`NEXT_PUBLIC_NEXSERV_API_URL` points to a backend. By default Axum reads
`../out` relative to the backend crate; set `NEXSERV_WEB_DIR` to override it.

Environment overrides:

| Variable | Default | Purpose |
|---|---|---|
| `NEXSERV_HOST` | `127.0.0.1` | Bind address. Use `0.0.0.0` for LAN access. |
| `NEXSERV_PORT` | `8443` | Initial bind port. |
| `NEXSERV_DATA_DIR` | `~/.nexserv` | SQLite DB + local state. |
| `NEXSERV_WEB_DIR` | `../out` | Directory containing exported frontend assets. |
| `NEXSERV_CORS_ORIGINS` | `http://localhost:3000,http://127.0.0.1:3000` | Allowed dashboard origins. |
| `NEXSERV_MAX_UPLOAD_BYTES` | `8589934592` (8 GiB) | Per-file upload cap. |
| `NEXSERV_ADMIN_USER` / `NEXSERV_ADMIN_PASSWORD` | — | Bootstrap admin (first run only). |
| `NEXSERV_REMOTE_URL` / `NEXSERV_REMOTE_TLS` | — | Remote-access info shown by `/network`. |
| `RUST_LOG` | `nexserv=info,tower_http=info` | Log filter. |

## API

Base path `/api/v1`. Success responses are plain JSON matching
`lib/api/types.ts`. Errors are always:

```json
{ "error": { "code": "ERROR_CODE", "message": "human readable" } }
```

| Endpoint | Notes |
|---|---|
| `GET /health` | Liveness probe (public). |
| `GET /server/status` | Hostname, uptime, Android props, battery/thermal when readable. |
| `POST /server/restart` | Re-execs the binary with a short bind delay. |
| `GET /metrics/live` | CPU/RAM/storage %, net rates, 32-sample history ring. |
| `GET /metrics/performance?range=1h\|6h\|24h\|7d` | Downsampled cpu/ram series from SQLite. |
| `GET /storage` | statvfs totals + per-category byte scan (cached 2 min). |
| `GET /photos?album=` | Photo index (SQLite) backed by `{storage}/photos/`. |
| `GET /photos/albums` | Albums derived from first-level dirs under `photos/`. |
| `POST /photos` | Multipart `files` upload → indexed immediately. |
| `GET /photos/{id}/content` | Inline image/video stream for `<img src>`. |
| `GET /files?path=` | Directory listing; `FileEntry.id` encodes the rel path. |
| `POST /files` | Multipart `path` + `files` upload (auto-rename on conflict). |
| `POST /files/folders` | `{path, name}` mkdir. |
| `DELETE /files/{id}` | Delete file or folder (recursive for dirs). |
| `GET /files/content?id=` | Attachment download. |
| `GET /devices` · `PATCH /devices/{id}` · `DELETE /devices/{id}` | Device registry; host row is protected. |
| `POST /devices` · `POST /devices/{id}/heartbeat` | Pairing + presence (extra, not in dashboard contract). |
| `GET /network` | Interfaces, gateway, DNS, latency, ports, traffic totals. |
| `GET /settings` · `PATCH /settings` | ServerSettings JSON, whitelisted partial merge. |
| `GET /notifications` | Latest 50 notifications. |
| `POST /auth/setup` · `/auth/login` · `/auth/logout` · `GET /auth/session` | Session-token auth (see below). |

## Security model

- Binds `127.0.0.1` by default — LAN/remote access requires
  `NEXSERV_HOST=0.0.0.0` explicitly.
- Passwords: Argon2id (PHC strings), never plaintext.
- Sessions: 256-bit bearer tokens; only SHA-256 hashes are stored.
  `sessionTimeoutMinutes` setting controls expiry.
- `requireAuth` setting (default **off** so the dashboard works out of the
  box) gates every `/api/v1` route except `/health` and `/auth/*`.
  Enable via `PATCH /settings` or the dashboard Settings page.
- First run: `POST /auth/setup {username,password}` creates the admin
  (only while the users table is empty), or set `NEXSERV_ADMIN_*` env vars.
- Login/setup are rate-limited to 10 attempts/min/IP.
- All filesystem paths are resolved under `storageRoot` with `..`,
  backslash, `:` and symlink-escape rejection. Uploads never overwrite —
  conflicts are auto-renamed `name (n).ext`.
- CORS is restricted to `NEXSERV_CORS_ORIGINS`.

## Android / Termux

See `scripts/nexserv-install.sh`. Notes:

- No root needed; everything lives under `$HOME/.nexserv` + the configured
  `storageRoot` (default `~/.nexserv/storage`).
- If Node.js and pnpm are installed, the installer builds the frontend; it
  then installs it under
  `$PREFIX/share/nexserv/web` along with the Rust server. To avoid a frontend
  build on-device, build `out/` on a Node.js host and copy it into the project
  before running the installer. Re-run the installer after updates.
- The default UI and API are available together at `http://127.0.0.1:8443/`;
  use `http://<phone-ip>:8443/` only after explicitly enabling LAN binding
  with `NEXSERV_HOST=0.0.0.0`.
- Battery/thermal/sysfs probes degrade to `null`/`0` when SELinux blocks
  them — the API reports `batteryPercent: null` rather than guessing.
- SSID and Wi-Fi signal are not exposed to unprivileged apps and are
  returned as absent fields.
- `getprop` is used for Android version/model/DNS when available.

## Known limitations

- TLS termination (`httpsOnly`, `remoteAccess.tlsEnabled`) is not yet
  implemented — settings are stored but have no effect until the rustls
  stage lands.
- `certificateExpiresAt` is empty until then (UI shows "Invalid Date" —
  cosmetic, needs a frontend guard or TLS).
- `takenAt` for photos uses file mtime, not EXIF DateTimeOriginal.
- Device online/idle status relies on `POST /devices/{id}/heartbeat`;
  the dashboard has no heartbeat caller yet, so paired devices show
  offline until a client implementation exists.
- Folder `sizeBytes` is reported as 0 (only `itemCount` is meaningful).
