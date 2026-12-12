//! mDNS TV discovery (GuardService / NsdManager announces `_tvlatch._tcp`, port 4317).
//!
//! `discover_tvs` browses `_tvlatch._tcp.local.` for ~2-3 s and returns a list of
//! `{name, host/ip, port, txt(api/ver)}` sorted by name.
//! Errors become an empty list + a log line — it never blocks the UI longer than the timeout.

use std::collections::HashMap;
use std::time::Duration;

use mdns_sd::{ServiceDaemon, ServiceEvent};
use serde::Serialize;

pub const SERVICE_TYPE: &str = "_tvlatch._tcp.local.";
pub const DEFAULT_TIMEOUT_SECS: u64 = 3;

/// A single discovered TV.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredTv {
    /// mDNS instance name (e.g. "TvLatch-LivingRoom").
    pub name: String,
    /// Host announced by the TV (usually `*.local.`).
    pub host: String,
    /// First IP address from the record (IPv4 preferred), empty when none.
    pub ip: String,
    /// Port from the SRV record (TV: 4317).
    pub port: u16,
    /// TXT records (e.g. api="1", ver="0.2.0").
    pub txt: HashMap<String, String>,
    /// Ready-to-paste address for the address field: `http://<ip|host>:<port>`.
    pub address: String,
}

/// Browses `_tvlatch._tcp.local.` for `timeout_secs` (default 3 s).
///
/// Blocks the calling thread for at most ~timeout; errors (no multicast,
/// no socket permission) give an empty list + a log line on stderr.
pub fn discover_tvs(timeout_secs: Option<u64>) -> Vec<DiscoveredTv> {
    let timeout = Duration::from_secs(timeout_secs.unwrap_or(DEFAULT_TIMEOUT_SECS).clamp(1, 10));

    let daemon = match ServiceDaemon::new() {
        Ok(d) => d,
        Err(err) => {
            eprintln!("[discovery] mdns daemon: {err}");
            return Vec::new();
        }
    };

    let receiver = match daemon.browse(SERVICE_TYPE) {
        Ok(rx) => rx,
        Err(err) => {
            eprintln!("[discovery] browse {SERVICE_TYPE}: {err}");
            return Vec::new();
        }
    };

    let deadline = std::time::Instant::now() + timeout;
    let mut found: HashMap<String, DiscoveredTv> = HashMap::new();

    while let Ok(remaining) = deadline.checked_duration_since(std::time::Instant::now()).ok_or(()) {
        match receiver.recv_timeout(remaining) {
            Ok(ServiceEvent::ServiceResolved(info)) => {
                let name = info.get_fullname().trim_end_matches('.').to_string();
                let host = info.get_hostname().trim_end_matches('.').to_string();
                let ip = info
                    .get_addresses()
                    .iter()
                    .find(|a| a.is_ipv4())
                    .or_else(|| info.get_addresses().iter().next())
                    .map(|a| a.to_string())
                    .unwrap_or_default();
                let port = info.get_port();
                let txt: HashMap<String, String> = info
                    .get_properties()
                    .iter()
                    .map(|p| (p.key().to_string(), p.val_str().to_string()))
                    .collect();
                let base = if ip.is_empty() { host.clone() } else { ip.clone() };
                found.insert(
                    name.clone(),
                    DiscoveredTv {
                        name,
                        host,
                        ip: base.clone(),
                        port,
                        txt,
                        address: format!("http://{base}:{port}"),
                    },
                );
            }
            // Removed instances drop off the list; channel errors end the loop.
            Ok(ServiceEvent::ServiceRemoved(_, fullname)) => {
                found.remove(fullname.trim_end_matches('.'));
            }
            Ok(_) => {}
            Err(_) => break, // receive timeout == end of the browse window
        }
    }

    let mut list: Vec<DiscoveredTv> = found.into_values().collect();
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    eprintln!("[discovery] TVs found: {}", list.len());
    list
}

/// Tauri command: `discover_tvs(timeout_secs?)`.
///
/// `async` + `spawn_blocking` so that mDNS browsing does not park the
/// Tauri async runtime (and with it the UI) longer than the timeout.
#[tauri::command(rename_all = "snake_case")]
pub async fn discover_tvs_cmd(timeout_secs: Option<u64>) -> Result<Vec<DiscoveredTv>, String> {
    tauri::async_runtime::spawn_blocking(move || discover_tvs(timeout_secs))
        .await
        .map_err(|err| format!("discovery task: {err}"))
}
