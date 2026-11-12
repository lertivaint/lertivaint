//! E13 — Sync / PWA: local-first reading list, optional cloud (opt-in).

use serde::{Deserialize, Serialize};
use std::sync::Mutex;

const ENV_PWA: &str = "LERTIVAINT_PWA";
const ENV_PWA_ACK: &str = "LERTIVAINT_PWA_ACK";
const ENV_SYNC_CLOUD: &str = "LERTIVAINT_SYNC_CLOUD";
const ENV_STRICT: &str = "LERTIVAINT_SYNC_PWA_STRICT";

static READING_LIST: Mutex<Vec<ReadingListEntry>> = Mutex::new(Vec::new());

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReadingListEntry {
    pub id: u64,
    pub url: String,
    pub title: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct SyncPwaProductionGate {
    pub pwa_enabled: bool,
    pub pwa_acknowledged: bool,
    pub service_worker_stub_ready: bool,
    pub reading_list_ready: bool,
    pub local_only_default: bool,
    pub cloud_sync_enabled: bool,
    pub strict_enabled: bool,
    pub production_ready: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct PwaInstallStatus {
    pub eligible: bool,
    pub manifest_path: String,
    pub service_worker_path: String,
}

pub fn pwa_enabled() -> bool {
    std::env::var(ENV_PWA)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn pwa_acknowledged() -> bool {
    std::env::var(ENV_PWA_ACK)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn cloud_sync_enabled() -> bool {
    std::env::var(ENV_SYNC_CLOUD)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn strict_enabled() -> bool {
    std::env::var(ENV_STRICT)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn local_only_default() -> bool {
    !cloud_sync_enabled()
}

pub fn service_worker_stub_ready() -> bool {
    true
}

pub fn add_reading_list_item(url: &str, title: &str) -> Result<ReadingListEntry, &'static str> {
    let url = url.trim();
    if url.is_empty() {
        return Err("url_empty");
    }
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("url_must_be_http");
    }
    let mut list = READING_LIST.lock().map_err(|_| "lock_poisoned")?;
    let id = list.len() as u64 + 1;
    let entry = ReadingListEntry {
        id,
        url: url.to_string(),
        title: if title.trim().is_empty() {
            url.to_string()
        } else {
            title.trim().to_string()
        },
    };
    list.push(entry.clone());
    Ok(entry)
}

pub fn reading_list_items() -> Vec<ReadingListEntry> {
    READING_LIST.lock().map(|l| l.clone()).unwrap_or_default()
}

#[cfg(test)]
fn clear_reading_list() {
    if let Ok(mut list) = READING_LIST.lock() {
        list.clear();
    }
}

pub fn pwa_install_status() -> PwaInstallStatus {
    PwaInstallStatus {
        eligible: pwa_enabled() && pwa_acknowledged(),
        manifest_path: "manifest.webmanifest".into(),
        service_worker_path: "service-worker.js".into(),
    }
}

pub fn evaluate_sync_pwa_production_gate() -> SyncPwaProductionGate {
    let pwa_enabled = pwa_enabled();
    let pwa_acknowledged = pwa_acknowledged();
    let service_worker_stub_ready = service_worker_stub_ready();
    let reading_list_ready = true;
    let local_only_default = local_only_default();
    let cloud_sync_enabled = cloud_sync_enabled();
    let strict_enabled = strict_enabled();
    let production_ready = strict_enabled
        && pwa_enabled
        && pwa_acknowledged
        && service_worker_stub_ready
        && reading_list_ready
        && local_only_default;
    SyncPwaProductionGate {
        pwa_enabled,
        pwa_acknowledged,
        service_worker_stub_ready,
        reading_list_ready,
        local_only_default,
        cloud_sync_enabled,
        strict_enabled,
        production_ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_list_mvp() {
        clear_reading_list();
        let e = add_reading_list_item("https://example.com/", "Example").unwrap();
        assert_eq!(e.title, "Example");
        assert_eq!(reading_list_items().len(), 1);
        clear_reading_list();
    }

    #[test]
    fn local_only_by_default() {
        std::env::remove_var(ENV_SYNC_CLOUD);
        assert!(local_only_default());
    }

    #[test]
    fn gate_strict() {
        std::env::remove_var(ENV_SYNC_CLOUD);
        std::env::set_var(ENV_PWA, "1");
        std::env::set_var(ENV_PWA_ACK, "1");
        std::env::set_var(ENV_STRICT, "1");
        let gate = evaluate_sync_pwa_production_gate();
        assert!(gate.production_ready);
        std::env::remove_var(ENV_PWA);
        std::env::remove_var(ENV_PWA_ACK);
        std::env::remove_var(ENV_STRICT);
    }
}
