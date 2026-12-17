//! Host/system information: CPU, memory, uptime, Android props, battery,
//! thermal zones. Everything degrades gracefully when a probe is unavailable
//! (restricted Android SELinux, non-Linux dev machines, etc.).

use std::sync::OnceLock;

use sysinfo::{Networks, System};

use crate::config::is_android;

/// Live sysinfo handles. `System` is refreshed by the metrics sampler;
/// `Networks` is refreshed on demand by the network handler.
pub struct SysProbe {
    pub system: System,
    pub networks: Networks,
}

impl SysProbe {
    pub fn new() -> Self {
        let mut system = System::new();
        // Prime CPU metrics so the first delta is meaningful.
        system.refresh_cpu_all();
        system.refresh_memory();
        Self {
            system,
            networks: Networks::new_with_refreshed_list(),
        }
    }

    /// CPU utilisation 0-100 since the previous refresh.
    pub fn cpu_percent(&mut self) -> f64 {
        self.system.refresh_cpu_all();
        self.system.global_cpu_usage() as f64
    }

    /// (used_bytes, total_bytes)
    pub fn memory(&mut self) -> (u64, u64) {
        self.system.refresh_memory();
        (self.system.used_memory(), self.system.total_memory())
    }

    /// Cumulative (rx_bytes, tx_bytes) across all interfaces.
    pub fn net_totals(&mut self) -> (u64, u64) {
        self.networks.refresh(true);
        let mut rx = 0u64;
        let mut tx = 0u64;
        for (_, data) in self.networks.iter() {
            rx += data.received();
            tx += data.transmitted();
        }
        (rx, tx)
    }
}

pub fn hostname() -> String {
    gethostname::gethostname()
        .to_string_lossy()
        .to_string()
}

pub fn uptime_seconds() -> u64 {
    System::uptime()
}

/// "Android 14" on Android, "Windows 11"-style elsewhere.
pub fn os_version_string() -> String {
    let name = System::name().unwrap_or_else(|| "unknown".into());
    match System::os_version() {
        Some(v) => format!("{name} {v}"),
        None => name,
    }
}

// ------------------------------------------------------------- Android -----

#[derive(Debug, Default, Clone)]
pub struct AndroidProps {
    pub release: Option<String>,
    pub model: Option<String>,
    pub manufacturer: Option<String>,
    pub device: Option<String>,
}

fn read_prop_file(path: &str, key: &str) -> Option<String> {
    let content = std::fs::read_to_string(path).ok()?;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            if let Some(v) = rest.strip_prefix('=') {
                let v = v.trim().trim_matches('"').trim_matches('\'');
                if !v.is_empty() {
                    return Some(v.to_string());
                }
            }
        }
    }
    None
}

/// Read an Android system property. Tries `getprop` first (present in
/// Termux), then falls back to parsing build.prop files.
fn android_prop(key: &str) -> Option<String> {
    // getprop is fast and authoritative on-device.
    if let Ok(out) = std::process::Command::new("getprop").arg(key).output() {
        if out.status.success() {
            let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !v.is_empty() {
                return Some(v);
            }
        }
    }
    for path in [
        "/system/build.prop",
        "/vendor/build.prop",
        "/product/build.prop",
        "/system_ext/build.prop",
    ] {
        if let Some(v) = read_prop_file(path, key) {
            return Some(v);
        }
    }
    None
}

static ANDROID_PROPS: OnceLock<AndroidProps> = OnceLock::new();

pub fn android_props() -> &'static AndroidProps {
    ANDROID_PROPS.get_or_init(|| {
        if !is_android() {
            return AndroidProps::default();
        }
        AndroidProps {
            release: android_prop("ro.build.version.release"),
            model: android_prop("ro.product.model"),
            manufacturer: android_prop("ro.product.manufacturer"),
            device: android_prop("ro.product.device"),
        }
    })
}

pub fn android_version_string() -> Option<String> {
    android_props()
        .release
        .as_ref()
        .map(|r| format!("Android {r}"))
}

pub fn device_model_string() -> Option<String> {
    let p = android_props();
    match (&p.manufacturer, &p.model) {
        (Some(m), Some(model)) if !model.is_empty() => Some(format!("{m} {model}")),
        (None, Some(model)) => Some(model.clone()),
        _ => p.device.clone(),
    }
}

// ------------------------------------------------------------- battery -----

/// (percent, charging). `None` when no battery info is exposed.
pub fn battery() -> Option<(u8, bool)> {
    let base = std::path::Path::new("/sys/class/power_supply");
    let entries = std::fs::read_dir(base).ok()?;
    for entry in entries.flatten() {
        let dir = entry.path();
        let is_battery = std::fs::read_to_string(dir.join("type"))
            .map(|t| t.trim().eq_ignore_ascii_case("battery"))
            .unwrap_or(false)
            || dir
                .file_name()
                .map(|n| n.to_string_lossy().to_ascii_lowercase().contains("battery"))
                .unwrap_or(false);
        if !is_battery {
            continue;
        }
        let capacity = std::fs::read_to_string(dir.join("capacity"))
            .ok()
            .and_then(|s| s.trim().parse::<u8>().ok())?;
        let status = std::fs::read_to_string(dir.join("status"))
            .unwrap_or_default()
            .trim()
            .to_string();
        let charging = matches!(
            status.as_str(),
            "Charging" | "Full" | "Not charging" // "Not charging" still means on external power on some devices
        ) || status.eq_ignore_ascii_case("charging");
        return Some((capacity, charging));
    }
    None
}

// ------------------------------------------------------------- thermal -----

/// Hottest readable thermal zone in °C, if any.
pub fn temperature_c() -> Option<f64> {
    let base = std::path::Path::new("/sys/class/thermal");
    let zones = std::fs::read_dir(base.join("thermal_zone0").parent().unwrap_or(base)).ok()?;
    let mut best: Option<f64> = None;
    for entry in zones.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("thermal_zone") {
            continue;
        }
        let dir = entry.path();
        if let Ok(raw) = std::fs::read_to_string(dir.join("temp")) {
            if let Ok(millideg) = raw.trim().parse::<f64>() {
                // Android reports millidegrees; some platforms report whole °C.
                let celsius = if millideg > 1000.0 { millideg / 1000.0 } else { millideg };
                if (0.0..=150.0).contains(&celsius) {
                    best = Some(best.map_or(celsius, |b: f64| b.max(celsius)));
                }
            }
        }
    }
    best
}
