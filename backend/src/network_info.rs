//! Network information assembly for `GET /network`.
//!
//! Sources, in order of preference:
//!   - sysinfo `Networks` for per-interface IP/MAC/counters (works on
//!     Linux/Android via /proc/net/dev and friends),
//!   - /sys/class/net on unix for operstate + wireless detection,
//!   - /proc/net/route for the default gateway,
//!   - /etc/resolv.conf then `getprop net.dns*` for DNS,
//!   - /proc/net/tcp{,6} + udp{,6} for listening/open ports,
//!   - a short-timeout TCP connect for latency,
//!   - a cached best-effort public-IP lookup (plain HTTP).

use std::{
    collections::BTreeMap,
    net::{IpAddr, SocketAddr, TcpStream},
    time::{Duration, Instant},
};

use sysinfo::Networks;

use crate::{
    dto::{
        IfaceType, NetStatus, NetTotals, NetworkInfo, NetworkInterface, OpenPort, RemoteAccess,
        TunnelMethod,
    },
    errors::ApiResult,
    state::SharedState,
};

const PUBLIC_IP_TTL: Duration = Duration::from_secs(600);
const LATENCY_TARGET: &str = "1.1.1.1:443";
const LATENCY_TIMEOUT: Duration = Duration::from_millis(1200);

pub async fn collect(state: &SharedState) -> ApiResult<NetworkInfo> {
    let mut networks = Networks::new_with_refreshed_list();
    networks.refresh(true);

    let ifaces = interfaces(&mut networks);
    let gateway = default_gateway();
    let local_ip = primary_local_ip(&ifaces).unwrap_or_default();
    let dns = dns_servers();
    let latency_ms = measure_latency().await;
    let public_ip = public_ip(state).await;
    let open_ports = listening_ports(state);

    let (mut rx_b, mut tx_b) = (0u64, 0u64);
    for (_, d) in networks.iter() {
        rx_b += d.received();
        tx_b += d.transmitted();
    }

    let status = if local_ip.is_empty() {
        NetStatus::Disconnected
    } else if gateway.is_empty() {
        NetStatus::Limited
    } else {
        NetStatus::Connected
    };

    Ok(NetworkInfo {
        status,
        public_ip,
        local_ip,
        gateway,
        dns,
        latency_ms,
        interfaces: ifaces,
        remote_access: remote_access(&state.env),
        open_ports,
        totals: NetTotals {
            uploaded_bytes: tx_b,
            downloaded_bytes: rx_b,
        },
    })
}

// ---------------------------------------------------------- interfaces -----

fn pick_ip(ip_networks: &[sysinfo::IpNetwork]) -> String {
    // Prefer a non-link-local IPv4, then any IPv4, then IPv6.
    let mut any_v4 = String::new();
    let mut any_v6 = String::new();
    for net in ip_networks {
        match net.addr {
            IpAddr::V4(v4) => {
                let s = v4.to_string();
                if v4.is_link_local() {
                    continue;
                }
                if v4.is_private() {
                    return s;
                }
                if any_v4.is_empty() {
                    any_v4 = s;
                }
            }
            IpAddr::V6(v6) => {
                let s = v6.to_string();
                if !v6.is_loopback() && !v6.is_unicast_link_local() && any_v6.is_empty() {
                    any_v6 = s;
                }
            }
        }
    }
    if !any_v4.is_empty() {
        any_v4
    } else {
        any_v6
    }
}

fn interfaces(networks: &mut Networks) -> Vec<NetworkInterface> {
    let mut out: Vec<NetworkInterface> = networks
        .iter()
        .filter(|(name, _)| name.as_str() != "lo")
        .map(|(name, data)| {
            let mac = data.mac_address().to_string();
            NetworkInterface {
                name: name.clone(),
                iface_type: classify_iface(&name),
                ip_address: pick_ip(data.ip_networks()),
                mac_address: if mac.is_empty() || mac == "00:00:00:00:00:00" {
                    "—".to_string()
                } else {
                    mac
                },
                active: iface_active(&name, data),
                // SSID / signal strength are not exposed to unprivileged
                // Android apps — left unset rather than fabricated.
                ssid: None,
                signal_percent: None,
            }
        })
        .collect();
    out.sort_by(|a, b| b.active.cmp(&a.active).then(a.name.cmp(&b.name)));
    out
}

fn classify_iface(name: &str) -> IfaceType {
    let n = name.to_ascii_lowercase();
    if n.starts_with("tun") || n.starts_with("tap") || n.starts_with("wg") || n.contains("ipsec") {
        IfaceType::Vpn
    } else if n.starts_with("rmnet")
        || n.starts_with("wwan")
        || n.starts_with("ccmni")
        || n.starts_with("pdp")
        || n.starts_with("v4-rmnet")
    {
        IfaceType::Cellular
    } else if n.starts_with("wlan") || n.starts_with("wifi") || n.starts_with("wl") {
        IfaceType::Wifi
    } else {
        #[cfg(unix)]
        {
            // /sys/class/net/<if>/wireless exists for wireless devices.
            if std::path::Path::new(&format!("/sys/class/net/{name}/wireless")).exists() {
                return IfaceType::Wifi;
            }
        }
        IfaceType::Ethernet
    }
}

fn iface_active(_name: &str, data: &sysinfo::NetworkData) -> bool {
    #[cfg(unix)]
    {
        let state = std::fs::read_to_string(format!("/sys/class/net/{_name}/operstate"))
            .unwrap_or_default();
        let st = state.trim();
        if st == "down" || st == "lowerlayerdown" || st == "notpresent" {
            return false;
        }
        if st == "up" {
            return true;
        }
    }
    // Fallback: has received or transmitted bytes.
    data.received() > 0 || data.transmitted() > 0
}

fn primary_local_ip(ifaces: &[NetworkInterface]) -> Option<String> {
    ifaces
        .iter()
        .find(|i| i.active && !i.ip_address.is_empty())
        .map(|i| i.ip_address.clone())
        .or_else(|| {
            ifaces
                .iter()
                .find(|i| !i.ip_address.is_empty())
                .map(|i| i.ip_address.clone())
        })
}

// ------------------------------------------------------------- gateway -----

/// Default gateway from /proc/net/route (Linux/Android).
fn default_gateway() -> String {
    #[cfg(unix)]
    {
        if let Ok(content) = std::fs::read_to_string("/proc/net/route") {
            for line in content.lines().skip(1) {
                let cols: Vec<&str> = line.split_whitespace().collect();
                // Iface Destination Gateway Flags RefCnt Use Metric Mask MTU Window IRTT
                if cols.len() >= 8 && cols[1] == "00000000" {
                    if let Some(ip) = hex_ip(cols[2]) {
                        return ip;
                    }
                }
            }
        }
    }
    String::new()
}

/// /proc/net/route stores IPv4 addresses as little-endian hex.
#[cfg(unix)]
fn hex_ip(hex: &str) -> Option<String> {
    let v = u32::from_str_radix(hex, 16).ok()?;
    Some(std::net::Ipv4Addr::from(v.to_le_bytes()).to_string())
}

// ----------------------------------------------------------------- dns -----

fn dns_servers() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();

    #[cfg(unix)]
    if let Ok(content) = std::fs::read_to_string("/etc/resolv.conf") {
        for line in content.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("nameserver") {
                let ip = rest.trim();
                if ip.parse::<IpAddr>().is_ok() && !out.iter().any(|d| d == ip) {
                    out.push(ip.to_string());
                }
            }
        }
    }

    // Android often lacks /etc/resolv.conf — net.dns* properties work.
    if out.is_empty() {
        for key in ["net.dns1", "net.dns2", "net.dns3", "net.dns4"] {
            if let Ok(o) = std::process::Command::new("getprop").arg(key).output() {
                let v = String::from_utf8_lossy(&o.stdout).trim().to_string();
                if v.parse::<IpAddr>().is_ok() && !out.contains(&v) {
                    out.push(v);
                }
            }
        }
    }

    out
}

// -------------------------------------------------------------- latency ----

async fn measure_latency() -> u64 {
    let start = Instant::now();
    let res = tokio::time::timeout(
        LATENCY_TIMEOUT,
        tokio::task::spawn_blocking(move || TcpStream::connect(LATENCY_TARGET)),
    )
    .await;
    match res {
        Ok(Ok(Ok(_))) => start.elapsed().as_millis() as u64,
        _ => {
            // Fallback: try the default gateway on port 53.
            let gw = default_gateway();
            if gw.is_empty() {
                return 0;
            }
            let start = Instant::now();
            let target = format!("{gw}:53");
            match tokio::time::timeout(
                Duration::from_millis(800),
                tokio::task::spawn_blocking(move || TcpStream::connect(target)),
            )
            .await
            {
                Ok(Ok(Ok(_))) => start.elapsed().as_millis() as u64,
                _ => 0,
            }
        }
    }
}

// ------------------------------------------------------------ public ip ----

/// Best-effort public IP via plain-HTTP endpoints. Cached for 10 minutes;
/// failures return the last known value or an empty string.
async fn public_ip(state: &SharedState) -> String {
    {
        let cache = state.public_ip.lock().unwrap();
        if let Some((ip, at)) = cache.as_ref() {
            if at.elapsed() < PUBLIC_IP_TTL && !ip.is_empty() {
                return ip.clone();
            }
        }
    }
    for (host, path) in [
        ("api.ipify.org", "/"),
        ("ifconfig.me", "/ip"),
        ("icanhazip.com", "/"),
    ] {
        if let Some(ip) = http_get_text(host, 80, path, 1500).await {
            let ip = ip.trim().to_string();
            if ip.parse::<IpAddr>().is_ok() {
                *state.public_ip.lock().unwrap() = Some((ip.clone(), Instant::now()));
                return ip;
            }
        }
    }
    state
        .public_ip
        .lock()
        .unwrap()
        .as_ref()
        .map(|(ip, _)| ip.clone())
        .unwrap_or_default()
}

/// Minimal HTTP/1.0 GET returning the body as text. No TLS, no deps.
async fn http_get_text(host: &str, port: u16, path: &str, timeout_ms: u64) -> Option<String> {
    let addr: SocketAddr = tokio::net::lookup_host((host, port))
        .await
        .ok()?
        .next()?;
    let mut stream = tokio::time::timeout(
        Duration::from_millis(timeout_ms),
        tokio::net::TcpStream::connect(addr),
    )
    .await
    .ok()?
    .ok()?;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let req = format!(
        "GET {path} HTTP/1.0\r\nHost: {host}\r\nUser-Agent: nexserv\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(req.as_bytes()).await.ok()?;
    let mut buf = Vec::with_capacity(512);
    let mut chunk = [0u8; 512];
    loop {
        let n = stream.read(&mut chunk).await.ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") || buf.len() > 8192 {
            break;
        }
    }
    let header_end = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|i| i + 4)
        .unwrap_or(buf.len());
    let headers = String::from_utf8_lossy(&buf[..header_end]);
    if !headers.starts_with("HTTP/1.") || !headers.contains(" 200") {
        return None;
    }
    let mut body = buf[header_end..].to_vec();
    loop {
        let n = stream.read(&mut chunk).await.ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..n]);
        if body.len() > 4096 {
            break;
        }
    }
    String::from_utf8(body).ok()
}

// ------------------------------------------------------------ open ports ---

/// Listening TCP ports + bound UDP ports from /proc/net/{tcp,tcp6,udp,udp6}.
fn listening_ports(state: &SharedState) -> Vec<OpenPort> {
    let our_port = state
        .bind_addr
        .read()
        .unwrap()
        .map(|a| a.port())
        .unwrap_or(0);

    let mut ports: BTreeMap<u16, &'static str> = BTreeMap::new();

    #[cfg(unix)]
    {
        for (file, proto, listen_only) in [
            ("/proc/net/tcp", "TCP", true),
            ("/proc/net/tcp6", "TCP", true),
            ("/proc/net/udp", "UDP", false),
            ("/proc/net/udp6", "UDP", false),
        ] {
            if let Ok(content) = std::fs::read_to_string(file) {
                for line in content.lines().skip(1) {
                    let cols: Vec<&str> = line.split_whitespace().collect();
                    if cols.len() < 4 {
                        continue;
                    }
                    // st == 0A is TCP LISTEN; for UDP every bound socket counts.
                    if listen_only && cols[3] != "0A" {
                        continue;
                    }
                    if let Some((_, port_hex)) = cols[1].rsplit_once(':') {
                        if let Ok(p) = u16::from_str_radix(port_hex, 16) {
                            if p > 0 {
                                ports.entry(p).or_insert(proto);
                            }
                        }
                    }
                }
            }
        }
    }

    if our_port > 0 {
        ports.entry(our_port).or_insert("TCP");
    }

    ports
        .into_iter()
        .map(|(port, proto)| OpenPort {
            port,
            protocol: proto.to_string(),
            service: if port == our_port {
                "NexServ API (Axum)".to_string()
            } else {
                "open".to_string()
            },
        })
        .collect()
}

// --------------------------------------------------------- remote access ---

fn remote_access(env: &crate::config::EnvConfig) -> RemoteAccess {
    match &env.remote_url {
        Some(url) if !url.is_empty() => RemoteAccess {
            enabled: true,
            method: TunnelMethod::Tunnel,
            url: url.clone(),
            tls_enabled: env.remote_tls,
            certificate_expires_at: String::new(),
        },
        _ => RemoteAccess {
            enabled: false,
            method: TunnelMethod::Tunnel,
            url: String::new(),
            tls_enabled: false,
            certificate_expires_at: String::new(),
        },
    }
}
