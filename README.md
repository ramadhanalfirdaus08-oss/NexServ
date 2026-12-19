# NexServ

<p align="center">
  <img src="https://img.shields.io/badge/NexServ-Personal%20Cloud-0D1117?style=for-the-badge&logo=server&logoColor=white" alt="NexServ"/>
  <img src="https://img.shields.io/badge/Platform-Android-3DDC84?style=for-the-badge&logo=android&logoColor=white" alt="Android"/>
  <img src="https://img.shields.io/badge/Runtime-Termux-000000?style=for-the-badge&logo=terminal&logoColor=white" alt="Termux"/>
  <img src="https://img.shields.io/badge/License-AGPL--3.0-blue?style=for-the-badge" alt="AGPL-3.0"/>
</p>

<p align="center">
  <strong>Your Android. Your Server. Your Cloud.</strong>
</p>

<p align="center">
  Personal cloud server open-source untuk Android. Frontend dashboard Next.js + backend Rust (Axum) dengan SQLite — upload/download file, galeri foto, manajemen perangkat, monitoring server/storage/jaringan, dan autentikasi sesi. Dirancang berjalan di Android 8.0+ lewat <strong>Termux tanpa root</strong>.
</p>

<p align="left">
  &nbsp;&nbsp;&nbsp;&nbsp;
  <img src="https://skillicons.dev/icons?i=android,linux,rust,nextjs,react,ts,tailwind,sqlite&theme=dark" alt="NexServ Technology Stack"/>
</p>

---

## Preview

<p align="center">
  <img src="https://raw.githubusercontent.com/ramadhanalfirdaus08-oss/NexServ/main/dashboard.png" alt="NexServ Dashboard Preview" width="100%"/>
</p>

<p align="center">
  <em>NexServ Dashboard — Your Android. Your Server. Your Cloud.</em>
</p>

## Fitur

- **File manager** — jelajah, upload (multipart, auto-rename saat nama bentrok), buat folder, hapus, download. Aman dari path traversal & symlink escape.
- **Galeri foto** — upload foto, pengindeksan otomatis ke SQLite, album per folder, streaming konten untuk `<img>`.
- **Monitoring** — CPU/RAM/storage real-time (sampling tiap 2 detik), grafik performa 1 jam–7 hari, throughput jaringan.
- **Jaringan** — IP lokal/publik, gateway, DNS, latensi, daftar port listening, info remote access.
- **Perangkat** — pairing perangkat, trust/revoke, heartbeat.
- **Keamanan** — hashing password Argon2id, sesi bearer token (hanya hash SHA-256 disimpan di DB), rate limit login, `requireAuth` opsional, default bind localhost.
- **Android-aware** — deteksi Termux/Android, baca `getprop`, battery & thermal zone via sysfs (degradasi aman ke `null` jika diblokir SELinux).

## Struktur project

```text
.
├── app/  components/  lib/  hooks/   # Frontend Next.js 16 (kontrak API read-only)
│   └── lib/api/{client,types,mock}.ts # Kontrak API yang diikuti backend
├── backend/                          # Backend Rust + Axum
│   ├── Cargo.toml
│   ├── migrations/001_init.sql       # Skema SQLite
│   ├── src/
│   │   ├── main.rs / lib.rs / routes.rs / state.rs / config.rs
│   │   ├── db.rs / settings_store.rs / dto.rs / errors.rs
│   │   ├── fs_store.rs               # Filesystem aman + ID file
│   │   ├── metrics.rs / network_info.rs / system_info.rs / photo_index.rs
│   │   ├── auth/{password,middleware}.rs
│   │   └── handlers/                 # server, metrics, storage, photos,
│   │                                 # files, devices, network, settings,
│   │                                 # notifications, auth
│   └── tests/api.rs                  # Integration test end-to-end
└── scripts/
    ├── nexserv-install.sh            # Build & install di Termux
    └── build-android.sh              # Cross-compile via Android NDK
```

Dokumentasi backend detail (env vars, model keamanan, limitasi): [`backend/README.md`](backend/README.md).

## Menjalankan backend (development)

Butuh [Rust](https://rustup.rs) stable. Di Windows tanpa Visual Studio Build Tools, pakai toolchain GNU:

```bash
cd backend
cargo run                                    # default: http://127.0.0.1:8443
# Windows GNU toolchain:
cargo +stable-x86_64-pc-windows-gnu run
```

Environment variables:

| Variabel | Default | Fungsi |
|---|---|---|
| `NEXSERV_HOST` | `127.0.0.1` | Alamat bind. `0.0.0.0` untuk akses LAN. |
| `NEXSERV_PORT` | `8443` | Port awal. |
| `NEXSERV_DATA_DIR` | `~/.nexserv` | Lokasi database SQLite + state. |
| `NEXSERV_CORS_ORIGINS` | `http://localhost:3000,http://127.0.0.1:3000` | Origin dashboard yang diizinkan. |
| `NEXSERV_MAX_UPLOAD_BYTES` | 8 GiB | Batas ukuran per file upload. |
| `NEXSERV_ADMIN_USER` / `NEXSERV_ADMIN_PASSWORD` | — | Bootstrap akun admin (first run saja). |
| `NEXSERV_REMOTE_URL` / `NEXSERV_REMOTE_TLS` | — | Info remote access di `/network`. |
| `RUST_LOG` | `nexserv=info,tower_http=info` | Filter logging. |

## Menjalankan frontend (development)

```bash
pnpm install
pnpm dev
```

Dashboard berjalan di `http://localhost:3000`. Untuk menghubungkannya ke backend asli, buat file `.env.local`:

```env
NEXT_PUBLIC_NEXSERV_API_URL=http://127.0.0.1:8443
```

Tanpa variabel itu frontend berjalan dalam **mode mock** (data palsu — semua UI tetap bisa dipakai untuk development).

## Deploy di Android via Termux

Target utama: Android 8.0+ (API 26), **tanpa root**.

### 1. Install Termux

Install dari **F-Droid** (versi Play Store sudah deprecated dan tidak bisa `pkg update`).

### 2. Clone repository dan install dependency

```bash
pkg update && pkg upgrade -y
pkg install git rust clang make pkg-config -y

git clone https://github.com/ramadhanalfirdaus08-oss/NexServ.git
cd NexServ
```

Pastikan Cargo tersedia:

```bash
cargo --version
```

### 3. Build & install NexServ

Jalankan installer dari dalam folder repository:

```bash
bash scripts/nexserv-install.sh
```

Script akan menjalankan `cargo build --release` lalu memasang launcher `nexserv` ke `$PREFIX/bin` (dengan loop auto-restart). Build di HP bisa memakan waktu cukup lama, tergantung spesifikasi perangkat.

Alternatif: cross-compile dari laptop/PC pakai `scripts/build-android.sh` + Android NDK, lalu transfer binary hasilnya ke Termux.

### 4. Siapkan dashboard dan jalankan server

Pastikan hasil static export frontend tersedia di folder `out/` pada root project NexServ. Jika belum ada, siapkan hasil build frontend dari lingkungan development terlebih dahulu.

Jalankan NexServ:

```bash
nexserv
```

Secara default, server hanya menerima koneksi dari perangkat itu sendiri.

Untuk mengizinkan perangkat lain di jaringan lokal mengakses NexServ:

```bash
NEXSERV_HOST=0.0.0.0 nexserv
```

Jangan tutup sesi Termux selama server digunakan.

### 5. Akses dashboard dari perangkat lain

Cari alamat IPv4 lokal HP melalui pengaturan Wi-Fi Android atau Termux.

Contoh alamat IP:

```text
192.168.0.7
```

Buka browser pada perangkat lain yang terhubung ke jaringan Wi-Fi yang sama:

```text
http://192.168.0.7:8443/
```

Ganti alamat IP tersebut sesuai alamat HP yang menjalankan NexServ.

**Catatan:** akses LAN hanya tersedia selama server aktif dan jaringan mengizinkan komunikasi antarperangkat. Jangan membuka port NexServ langsung ke internet.

### 6. Auto-start (opsional)

```bash
pkg install termux-api termux-tools -y
termux-wake-lock                    # cegah CPU sleep
```

Pasang **Termux:Boot** (dari F-Droid), lalu buat file `~/.termux/boot/start-nexserv.sh`:

```bash
#!/data/data/com.termux/files/usr/bin/sh
termux-wake-lock
NEXSERV_HOST=0.0.0.0 nexserv
```

## API singkat

Base path `/api/v1`. Response error selalu `{ "error": { "code", "message" } }`.

| Endpoint | Fungsi |
|---|---|
| `GET /health` | Liveness probe (publik). |
| `GET/POST /auth/*` | setup, login, logout, session — token `ns_*`. |
| `GET /server/status` · `POST /server/restart` | Status host & restart. |
| `GET /metrics/live` · `GET /metrics/performance?range=` | Metrik CPU/RAM/storage/net. |
| `GET /storage` | Ringkasan pemakaian storage per kategori. |
| `GET/POST /photos` · `GET /photos/albums` · `GET /photos/{id}/content` | Galeri foto. |
| `GET/POST /files` · `POST /files/folders` · `DELETE /files/{id}` · `GET /files/content?id=` | File manager. |
| `GET/POST /devices` · `PATCH/DELETE /devices/{id}` · `POST /devices/{id}/heartbeat` | Manajemen perangkat. |
| `GET /network` | Info jaringan. |
| `GET/PATCH /settings` | Konfigurasi server. |
| `GET /notifications` | Notifikasi terbaru. |

## Keamanan

- Default bind `127.0.0.1` — akses LAN/remote harus opt-in eksplisit.
- Password di-hash Argon2id; sesi pakai token acak 256-bit (hanya hash SHA-256 yang disimpan di database).
- `requireAuth` default **mati** agar dashboard langsung bisa dipakai; aktifkan lewat halaman Settings.
- Rate limit 10 percobaan per menit untuk login & setup.
- Upload dibatasi `NEXSERV_MAX_UPLOAD_BYTES`; file tidak pernah ditimpa (auto-rename `nama (n).ext`).
- Jangan port-forward ke internet — untuk akses remote pakai tunnel (Tailscale/Cloudflare Tunnel).

## Testing backend

```bash
cd backend
cargo test        # 11 test: unit + integration API end-to-end
```

## Limitasi yang diketahui

- TLS termination (`httpsOnly`) belum diimplementasi — butuh tahap rustls.
- `takenAt` foto memakai mtime file, belum membaca EXIF DateTimeOriginal.
- SSID & sinyal WiFi tidak diekspos Android ke aplikasi unprivileged — field dikembalikan kosong.
- Status online perangkat bergantung heartbeat; frontend belum memanggil endpoint tersebut.

## Lisensi

AGPL-3.0
