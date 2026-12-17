//! API DTOs mirroring `lib/api/types.ts` in the dashboard.
//!
//! Serde `rename_all = "camelCase"` produces the exact field names the
//! TypeScript client expects. Optional fields that the frontend types as
//! required-but-nullable are emitted as `null` rather than skipped so the
//! JSON shape stays stable.

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------- server --

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ServerState {
    Online,
    Offline,
    Degraded,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerStatus {
    pub state: ServerState,
    pub hostname: String,
    pub version: String,
    pub uptime_seconds: u64,
    pub started_at: String,
    pub local_address: String,
    pub port: u16,
    pub android_version: Option<String>,
    pub device_model: Option<String>,
    /// `null` when the platform does not expose battery information
    /// (e.g. restricted Android SELinux policies).
    pub battery_percent: Option<u8>,
    pub charging: bool,
    /// `null` when no thermal zone is readable.
    pub temperature_c: Option<f64>,
}

// --------------------------------------------------------------- metrics --

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetricHistory {
    pub cpu: Vec<f64>,
    pub ram: Vec<f64>,
    pub storage: Vec<f64>,
    pub upload: Vec<f64>,
    pub download: Vec<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveMetrics {
    pub cpu_percent: f64,
    pub ram_percent: f64,
    pub ram_used_bytes: u64,
    pub ram_total_bytes: u64,
    pub storage_percent: f64,
    pub upload_bytes_per_sec: f64,
    pub download_bytes_per_sec: f64,
    pub history: MetricHistory,
    pub sampled_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformancePoint {
    pub timestamp: String,
    pub cpu: f64,
    pub ram: f64,
}

// --------------------------------------------------------------- storage --

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StorageCategoryId {
    Photos,
    Videos,
    Documents,
    Apps,
    Other,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageCategory {
    pub id: StorageCategoryId,
    pub label: String,
    pub bytes: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageSummary {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub free_bytes: u64,
    pub categories: Vec<StorageCategory>,
}

// ---------------------------------------------------------------- photos --

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Album {
    pub id: String,
    pub name: String,
    pub count: i64,
    pub cover_url: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Photo {
    pub id: String,
    pub title: String,
    pub url: String,
    pub album_id: String,
    pub taken_at: String,
    pub size_bytes: u64,
    pub width: u32,
    pub height: u32,
    pub device: String,
    pub favorite: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadResult {
    pub uploaded: usize,
}

// ----------------------------------------------------------------- files --

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FileKind {
    Folder,
    Image,
    Video,
    Audio,
    Document,
    Archive,
    Code,
    Other,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub id: String,
    pub name: String,
    pub kind: FileKind,
    pub path: String,
    pub size_bytes: u64,
    pub modified_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_count: Option<u64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateFolderRequest {
    pub path: String,
    pub name: String,
}

// --------------------------------------------------------------- devices --

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceType {
    Phone,
    Laptop,
    Desktop,
    Tablet,
    Tv,
}

impl Default for DeviceType {
    fn default() -> Self {
        DeviceType::Phone
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceStatus {
    Online,
    Idle,
    Offline,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub device_type: DeviceType,
    pub os: String,
    pub ip_address: String,
    pub status: DeviceStatus,
    pub last_seen: String,
    pub transferred_bytes: u64,
    pub trusted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_host: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DevicePatch {
    pub trusted: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceCreate {
    pub name: String,
    #[serde(default)]
    pub device_type: Option<DeviceType>,
    #[serde(default)]
    pub os: Option<String>,
    #[serde(default)]
    pub ip_address: Option<String>,
}

// --------------------------------------------------------------- network --

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum NetStatus {
    Connected,
    Limited,
    Disconnected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum IfaceType {
    Wifi,
    Ethernet,
    Cellular,
    Vpn,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkInterface {
    pub name: String,
    #[serde(rename = "type")]
    pub iface_type: IfaceType,
    pub ip_address: String,
    pub mac_address: String,
    pub active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signal_percent: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TunnelMethod {
    Tunnel,
    #[serde(rename = "port-forward")]
    PortForward,
    Tailscale,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteAccess {
    pub enabled: bool,
    pub method: TunnelMethod,
    pub url: String,
    pub tls_enabled: bool,
    pub certificate_expires_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenPort {
    pub port: u16,
    pub protocol: String,
    pub service: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetTotals {
    pub uploaded_bytes: u64,
    pub downloaded_bytes: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkInfo {
    pub status: NetStatus,
    pub public_ip: String,
    pub local_ip: String,
    pub gateway: String,
    pub dns: Vec<String>,
    pub latency_ms: u64,
    pub interfaces: Vec<NetworkInterface>,
    pub remote_access: RemoteAccess,
    pub open_ports: Vec<OpenPort>,
    pub totals: NetTotals,
}

// -------------------------------------------------------------- settings --

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThumbnailQuality {
    Low,
    Medium,
    High,
}

impl Default for ThumbnailQuality {
    fn default() -> Self {
        ThumbnailQuality::Medium
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl Default for LogLevel {
    fn default() -> Self {
        LogLevel::Info
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ServerSettings {
    pub server_name: String,
    pub port: u16,
    pub storage_root: String,
    pub auto_start_on_boot: bool,
    pub keep_awake: bool,
    pub wifi_only: bool,
    pub auto_backup_photos: bool,
    pub thumbnail_quality: ThumbnailQuality,
    pub require_auth: bool,
    pub two_factor: bool,
    pub https_only: bool,
    pub allow_new_devices: bool,
    pub session_timeout_minutes: u32,
    pub log_level: LogLevel,
}

impl Default for ServerSettings {
    fn default() -> Self {
        Self {
            server_name: String::new(), // filled from hostname at bootstrap
            port: 8443,
            storage_root: String::new(), // filled from env/data dir at bootstrap
            auto_start_on_boot: true,
            keep_awake: true,
            wifi_only: false,
            auto_backup_photos: true,
            thumbnail_quality: ThumbnailQuality::Medium,
            // Off by default so the dashboard works out of the box on
            // localhost/LAN; the user opts in via Settings → Security.
            require_auth: false,
            two_factor: false,
            https_only: false,
            allow_new_devices: true,
            session_timeout_minutes: 60,
            log_level: LogLevel::Info,
        }
    }
}

impl ServerSettings {
    /// Merge a partial PATCH body. Unknown keys are ignored; known keys are
    /// type-checked by serde. Returns an error string on invalid values.
    pub fn apply_patch(&mut self, patch: &serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
        const KNOWN: &[&str] = &[
            "serverName",
            "port",
            "storageRoot",
            "autoStartOnBoot",
            "keepAwake",
            "wifiOnly",
            "autoBackupPhotos",
            "thumbnailQuality",
            "requireAuth",
            "twoFactor",
            "httpsOnly",
            "allowNewDevices",
            "sessionTimeoutMinutes",
            "logLevel",
        ];
        for key in KNOWN {
            if let Some(value) = patch.get(*key) {
                // Round-trip the single field through serde to type-check it.
                let merged = serde_json::to_value(&*self).map_err(|e| e.to_string())?;
                let mut obj = merged.as_object().cloned().unwrap_or_default();
                obj.insert((*key).to_string(), value.clone());
                let candidate: ServerSettings =
                    serde_json::from_value(serde_json::Value::Object(obj)).map_err(|e| e.to_string())?;
                *self = candidate;
            }
        }
        if !(1024..=65535).contains(&self.port) {
            return Err("port must be between 1024 and 65535".into());
        }
        // serverName may legitimately be empty in the bootstrap window
        // (main.rs backfills it from the hostname at boot); only reject an
        // explicitly emptied value.
        if patch.contains_key("serverName") && self.server_name.trim().is_empty() {
            return Err("serverName must not be empty".into());
        }
        if patch.contains_key("storageRoot") && self.storage_root.trim().is_empty() {
            return Err("storageRoot must not be empty".into());
        }
        if self.session_timeout_minutes == 0 || self.session_timeout_minutes > 24 * 60 {
            return Err("sessionTimeoutMinutes must be between 1 and 1440".into());
        }
        Ok(())
    }
}

// ---------------------------------------------------------- notifications --

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum NotificationLevel {
    Info,
    Success,
    Warning,
}

impl Default for NotificationLevel {
    fn default() -> Self {
        NotificationLevel::Info
    }
}

impl std::fmt::Display for NotificationLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NotificationLevel::Info => write!(f, "info"),
            NotificationLevel::Success => write!(f, "success"),
            NotificationLevel::Warning => write!(f, "warning"),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Notification {
    pub id: String,
    pub title: String,
    pub body: String,
    pub created_at: String,
    pub level: NotificationLevel,
    pub read: bool,
}

// ------------------------------------------------------------------ auth --

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginResponse {
    pub token: String,
    pub expires_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInfo {
    pub username: String,
    pub expires_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthStatus {
    pub status: String,
    pub version: String,
}
