//! E13 — Sync / PWA: local-first reading list, optional cloud (opt-in).
//! B13 — iki cihaz export/import, PWA install UX, auth SSO stub ADR.

mod sync_depth;

use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Mutex;

pub use sync_depth::c13_sync_depth_competitor_gate;

pub const READING_LIST_SCHEMA: &str = "lertivaint-reading-list-v1";
pub const BOOKMARK_TREE_SCHEMA: &str = "lertivaint-bookmark-tree-v1";
pub const CLOUD_SYNC_ENVELOPE_SCHEMA: &str = "lertivaint-cloud-envelope-v1";

/// C13 ölçek D — rakip sync yüzeyleri (stub, secret yok).
pub const D100_SYNC_SURFACES: &[&str] = &[
    "bookmarks.tree",
    "reading_list.merge",
    "reading_list.bidirectional",
    "cloud.envelope.stub",
    "tabs.session.fixture",
    "conflict.last_writer_wins",
];

const ENV_PWA: &str = "LERTIVAINT_PWA";
const ENV_PWA_ACK: &str = "LERTIVAINT_PWA_ACK";
const ENV_SYNC_CLOUD: &str = "LERTIVAINT_SYNC_CLOUD";
const ENV_STRICT: &str = "LERTIVAINT_SYNC_PWA_STRICT";

static READING_LIST: Mutex<Vec<ReadingListEntry>> = Mutex::new(Vec::new());
static BOOKMARK_TREE: Mutex<Vec<BookmarkEntry>> = Mutex::new(Vec::new());
static CLOUD_STUB_PAYLOAD: Mutex<Option<String>> = Mutex::new(None);

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReadingListEntry {
    pub id: u64,
    pub url: String,
    pub title: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BookmarkEntry {
    pub id: u64,
    pub url: String,
    pub title: String,
    pub folder: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct BookmarkTreeSnapshot {
    pub schema: String,
    pub profile_id: String,
    pub entries: Vec<BookmarkEntry>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CloudSyncEnvelope {
    pub schema: String,
    pub device_id: String,
    pub revision: u64,
    pub fingerprint: String,
    pub payload: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct TabsSessionFixture {
    pub tab_count: u32,
    pub active_url: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct SyncDepthHostStatus {
    pub depth_ready: bool,
    pub bookmark_count: Option<usize>,
    pub bidirectional_total: Option<usize>,
    pub cloud_roundtrip_ok: bool,
    pub tabs_session_tabs: Option<u32>,
    pub merge_conflict_resolved: bool,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct SyncPwaProductionGate {
    pub pwa_enabled: bool,
    pub pwa_acknowledged: bool,
    pub service_worker_stub_ready: bool,
    pub reading_list_ready: bool,
    pub export_import_ready: bool,
    pub offline_shell_ready: bool,
    pub auth_stub_documented: bool,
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
    pub offline_shell_path: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ReadingListSnapshot {
    pub schema: String,
    pub profile_id: String,
    pub entries: Vec<ReadingListEntry>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct AuthStubStatus {
    pub sso_prepared: bool,
    pub provider: String,
    pub local_only_default: bool,
    pub adr_path: String,
    /// UD7.4 — ürün panelinde yalnızca bulut sync açıkken gösterilir.
    pub ui_visible: bool,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SyncUserError {
    #[error("pwa_ack_required")]
    PwaAckRequired,
    #[error("cloud_sync_ack_required")]
    CloudAckRequired,
}

/// UD6.3 — PWA opt-in (env ile üretim kapısı).
pub fn set_user_pwa_opt_in(enable: bool, ack: bool) -> Result<(), SyncUserError> {
    if enable && !ack {
        return Err(SyncUserError::PwaAckRequired);
    }
    if enable {
        std::env::set_var(ENV_PWA, "1");
        std::env::set_var(ENV_PWA_ACK, "1");
    } else {
        std::env::remove_var(ENV_PWA);
        std::env::remove_var(ENV_PWA_ACK);
    }
    Ok(())
}

/// UD6.3 — bulut sync opt-in (varsayılan kapalı, local-first).
pub fn set_user_cloud_sync(enable: bool, ack: bool) -> Result<(), SyncUserError> {
    if enable && !ack {
        return Err(SyncUserError::CloudAckRequired);
    }
    if enable {
        std::env::set_var(ENV_SYNC_CLOUD, "1");
    } else {
        std::env::remove_var(ENV_SYNC_CLOUD);
    }
    Ok(())
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SyncExportError {
    #[error("snapshot_serialize_failed")]
    Serialize,
    #[error("invalid_snapshot")]
    InvalidSnapshot,
    #[error("lock_poisoned")]
    LockPoisoned,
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

fn clear_reading_list() {
    if let Ok(mut list) = READING_LIST.lock() {
        list.clear();
    }
}

fn clear_bookmark_tree() {
    if let Ok(mut tree) = BOOKMARK_TREE.lock() {
        tree.clear();
    }
}

fn fingerprint_payload(payload: &str) -> String {
    let mut hasher = DefaultHasher::new();
    payload.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn merge_reading_entries(
    list: &mut Vec<ReadingListEntry>,
    incoming: Vec<ReadingListEntry>,
) -> usize {
    let mut merged = 0usize;
    for inc in incoming {
        if let Some(existing) = list.iter_mut().find(|e| e.url == inc.url) {
            if inc.id >= existing.id {
                *existing = inc;
                merged += 1;
            }
        } else {
            list.push(inc);
            merged += 1;
        }
    }
    merged
}

pub fn seed_bookmark_fixture() -> Result<usize, &'static str> {
    clear_bookmark_tree();
    let items = [
        ("https://bookmarks.example/root", "Root", "toolbar"),
        ("https://bookmarks.example/deep", "Deep", "menu"),
    ];
    let mut tree = BOOKMARK_TREE.lock().map_err(|_| "lock_poisoned")?;
    for (idx, (url, title, folder)) in items.into_iter().enumerate() {
        tree.push(BookmarkEntry {
            id: (idx + 1) as u64,
            url: url.into(),
            title: title.into(),
            folder: folder.into(),
        });
    }
    Ok(tree.len())
}

pub fn export_bookmark_tree(profile_id: &str) -> Result<String, SyncExportError> {
    let entries = BOOKMARK_TREE.lock().map(|t| t.clone()).unwrap_or_default();
    if entries.is_empty() {
        seed_bookmark_fixture().map_err(|_| SyncExportError::LockPoisoned)?;
    }
    let entries = BOOKMARK_TREE.lock().map(|t| t.clone()).unwrap_or_default();
    let snapshot = BookmarkTreeSnapshot {
        schema: BOOKMARK_TREE_SCHEMA.into(),
        profile_id: profile_id.trim().to_string(),
        entries,
    };
    serde_json::to_string_pretty(&snapshot).map_err(|_| SyncExportError::Serialize)
}

pub fn import_bookmark_tree(json: &str, merge: bool) -> Result<usize, SyncExportError> {
    let snapshot: BookmarkTreeSnapshot =
        serde_json::from_str(json).map_err(|_| SyncExportError::InvalidSnapshot)?;
    if snapshot.schema != BOOKMARK_TREE_SCHEMA {
        return Err(SyncExportError::InvalidSnapshot);
    }
    let mut tree = BOOKMARK_TREE
        .lock()
        .map_err(|_| SyncExportError::LockPoisoned)?;
    if !merge {
        tree.clear();
    }
    let start = tree.len();
    for entry in snapshot.entries {
        tree.push(entry);
    }
    Ok(tree.len().saturating_sub(start))
}

/// C13 D100 — A↔B reading list merge simülasyonu.
pub fn simulate_bidirectional_reading_list_sync() -> Result<(usize, usize), SyncExportError> {
    clear_reading_list();
    add_reading_list_item("https://a.example/", "A1").map_err(|_| SyncExportError::LockPoisoned)?;
    add_reading_list_item("https://b.example/", "A2").map_err(|_| SyncExportError::LockPoisoned)?;
    let exported_a = export_reading_list("device-a")?;
    clear_reading_list();
    import_reading_list(&exported_a, false)?;
    add_reading_list_item("https://c.example/", "B1").map_err(|_| SyncExportError::LockPoisoned)?;
    let exported_b = export_reading_list("device-b")?;
    clear_reading_list();
    let merged = import_reading_list(&exported_b, true)?;
    let total = reading_list_items().len();
    Ok((merged, total))
}

pub fn tabs_session_fixture() -> TabsSessionFixture {
    TabsSessionFixture {
        tab_count: 2,
        active_url: "https://example.com/".into(),
    }
}

pub fn cloud_sync_envelope_roundtrip(
    device_id: &str,
    payload: &str,
) -> Result<CloudSyncEnvelope, SyncExportError> {
    let trimmed = payload.trim();
    if trimmed.is_empty() || device_id.trim().is_empty() {
        return Err(SyncExportError::InvalidSnapshot);
    }
    let envelope = CloudSyncEnvelope {
        schema: CLOUD_SYNC_ENVELOPE_SCHEMA.into(),
        device_id: device_id.trim().to_string(),
        revision: 1,
        fingerprint: fingerprint_payload(trimmed),
        payload: trimmed.to_string(),
    };
    let json = serde_json::to_string(&envelope).map_err(|_| SyncExportError::Serialize)?;
    let decoded: CloudSyncEnvelope =
        serde_json::from_str(&json).map_err(|_| SyncExportError::InvalidSnapshot)?;
    if decoded.fingerprint != fingerprint_payload(&decoded.payload) {
        return Err(SyncExportError::InvalidSnapshot);
    }
    if let Ok(mut slot) = CLOUD_STUB_PAYLOAD.lock() {
        *slot = Some(decoded.payload.clone());
    }
    Ok(decoded)
}

pub fn cloud_sync_stub_push(
    device_id: &str,
    payload: &str,
) -> Result<CloudSyncEnvelope, SyncExportError> {
    if !cloud_sync_enabled() {
        return Err(SyncExportError::InvalidSnapshot);
    }
    cloud_sync_envelope_roundtrip(device_id, payload)
}

pub fn cloud_sync_stub_pull() -> Result<String, SyncExportError> {
    if !cloud_sync_enabled() {
        return Err(SyncExportError::InvalidSnapshot);
    }
    CLOUD_STUB_PAYLOAD
        .lock()
        .map_err(|_| SyncExportError::LockPoisoned)?
        .clone()
        .ok_or(SyncExportError::InvalidSnapshot)
}

/// Explorer — sync derinlik host (PWA ack sonrası).
pub fn sync_depth_host_status() -> SyncDepthHostStatus {
    if !pwa_acknowledged() && !pwa_enabled() {
        return SyncDepthHostStatus {
            depth_ready: false,
            bookmark_count: None,
            bidirectional_total: None,
            cloud_roundtrip_ok: false,
            tabs_session_tabs: None,
            merge_conflict_resolved: false,
            error: Some("pwa_ack_required".into()),
        };
    }
    let bookmarks = export_bookmark_tree("host").ok();
    let bidirectional = simulate_bidirectional_reading_list_sync().ok();
    let tabs = tabs_session_fixture();
    let cloud_ok = if cloud_sync_enabled() {
        cloud_sync_stub_push("host-device", r#"{"reading":true}"#).is_ok()
            && cloud_sync_stub_pull().is_ok()
    } else {
        cloud_sync_envelope_roundtrip("host-local", r#"{"local":true}"#).is_ok()
    };
    let conflict = import_conflict_self_test();
    let bookmark_count = bookmarks
        .as_ref()
        .and_then(|json| serde_json::from_str::<BookmarkTreeSnapshot>(json).ok())
        .map(|s| s.entries.len());
    let bidirectional_total = bidirectional.map(|(_, total)| total);
    let depth_ready = bookmarks.is_some()
        && bidirectional.is_some()
        && cloud_ok
        && tabs.tab_count >= 1
        && conflict;
    SyncDepthHostStatus {
        depth_ready,
        bookmark_count,
        bidirectional_total,
        cloud_roundtrip_ok: cloud_ok,
        tabs_session_tabs: Some(tabs.tab_count),
        merge_conflict_resolved: conflict,
        error: if depth_ready {
            None
        } else {
            Some("sync_depth_incomplete".into())
        },
    }
}

fn import_conflict_self_test() -> bool {
    clear_reading_list();
    if add_reading_list_item("https://conflict.example/", "old").is_err() {
        return false;
    }
    let mut list = match READING_LIST.lock() {
        Ok(guard) => guard,
        Err(_) => return false,
    };
    if let Some(row) = list
        .iter_mut()
        .find(|e| e.url == "https://conflict.example/")
    {
        row.id = 2;
        row.title = "new".into();
    }
    let snapshot = ReadingListSnapshot {
        schema: READING_LIST_SCHEMA.into(),
        profile_id: "conflict".into(),
        entries: list.clone(),
    };
    drop(list);
    let json = match serde_json::to_string(&snapshot) {
        Ok(v) => v,
        Err(_) => return false,
    };
    clear_reading_list();
    if add_reading_list_item("https://conflict.example/", "old").is_err() {
        return false;
    }
    import_reading_list(&json, true)
        .ok()
        .map(|_| {
            reading_list_items()
                .iter()
                .any(|e| e.url == "https://conflict.example/" && e.title == "new")
        })
        .unwrap_or(false)
}

pub fn pwa_install_status() -> PwaInstallStatus {
    PwaInstallStatus {
        eligible: pwa_enabled() && pwa_acknowledged(),
        manifest_path: "manifest.webmanifest".into(),
        service_worker_path: "service-worker.js".into(),
        offline_shell_path: "offline.html".into(),
    }
}

/// B13 — kabuk yer imi çubuğu → okuma listesi (export öncesi; URL ile tekilleştir).
pub fn merge_shell_bookmarks_into_reading_list(bookmarks: &[(String, String)]) -> usize {
    let mut added = 0usize;
    for (url, title) in bookmarks {
        let url = url.trim();
        if url.is_empty() {
            continue;
        }
        if let Ok(list) = READING_LIST.lock() {
            if list.iter().any(|e| e.url == url) {
                continue;
            }
            drop(list);
        } else {
            continue;
        }
        if add_reading_list_item(url, title).is_ok() {
            added += 1;
        }
    }
    added
}

pub fn export_reading_list(profile_id: &str) -> Result<String, SyncExportError> {
    let entries = reading_list_items();
    let snapshot = ReadingListSnapshot {
        schema: READING_LIST_SCHEMA.into(),
        profile_id: profile_id.trim().to_string(),
        entries,
    };
    serde_json::to_string_pretty(&snapshot).map_err(|_| SyncExportError::Serialize)
}

pub fn import_reading_list(json: &str, merge: bool) -> Result<usize, SyncExportError> {
    let snapshot: ReadingListSnapshot =
        serde_json::from_str(json).map_err(|_| SyncExportError::InvalidSnapshot)?;
    if snapshot.schema != READING_LIST_SCHEMA {
        return Err(SyncExportError::InvalidSnapshot);
    }
    let mut list = READING_LIST
        .lock()
        .map_err(|_| SyncExportError::LockPoisoned)?;
    if !merge {
        list.clear();
        let start = list.len();
        for entry in snapshot.entries {
            list.push(entry);
        }
        return Ok(list.len().saturating_sub(start));
    }
    Ok(merge_reading_entries(&mut list, snapshot.entries))
}

/// B13 — iki profil simülasyonu: A export → B import (local-first).
pub fn simulate_two_profile_sync(
    profile_a: &str,
    _profile_b: &str,
) -> Result<(usize, usize), SyncExportError> {
    clear_reading_list();
    add_reading_list_item("https://a.example/", "A1").map_err(|_| SyncExportError::LockPoisoned)?;
    add_reading_list_item("https://b.example/", "A2").map_err(|_| SyncExportError::LockPoisoned)?;
    let exported = export_reading_list(profile_a)?;
    clear_reading_list();
    let imported = import_reading_list(&exported, false)?;
    let count_b = reading_list_items().len();
    Ok((imported, count_b))
}

pub fn auth_stub_ui_visible() -> bool {
    cloud_sync_enabled()
}

pub fn auth_stub_status() -> AuthStubStatus {
    AuthStubStatus {
        sso_prepared: true,
        provider: "stub-oidc".into(),
        local_only_default: local_only_default(),
        adr_path: "docs/adr/468-b13-auth-sso-stub.md".into(),
        ui_visible: auth_stub_ui_visible(),
    }
}

fn workspace_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

pub fn offline_shell_ready() -> bool {
    workspace_root()
        .join("apps/explorer-desktop/ui/offline.html")
        .is_file()
}

pub fn auth_stub_documented() -> bool {
    workspace_root()
        .join("docs/adr/468-b13-auth-sso-stub.md")
        .is_file()
}

pub fn evaluate_sync_pwa_production_gate() -> SyncPwaProductionGate {
    let pwa_enabled = pwa_enabled();
    let pwa_acknowledged = pwa_acknowledged();
    let service_worker_stub_ready = service_worker_stub_ready();
    let reading_list_ready = true;
    let local_only_default = local_only_default();
    let cloud_sync_enabled = cloud_sync_enabled();
    let export_import_ready = export_reading_list("gate-self-test").is_ok();
    let offline_shell_ready = offline_shell_ready();
    let auth_stub_documented = auth_stub_documented();
    let strict_enabled = strict_enabled();
    let production_ready = strict_enabled
        && pwa_enabled
        && pwa_acknowledged
        && service_worker_stub_ready
        && reading_list_ready
        && export_import_ready
        && offline_shell_ready
        && auth_stub_documented
        && local_only_default;
    SyncPwaProductionGate {
        pwa_enabled,
        pwa_acknowledged,
        service_worker_stub_ready,
        reading_list_ready,
        export_import_ready,
        offline_shell_ready,
        auth_stub_documented,
        local_only_default,
        cloud_sync_enabled,
        strict_enabled,
        production_ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Global in-memory list; parallel `cargo test` otherwise races on macOS CI.
    static READING_LIST_TEST_LOCK: Mutex<()> = Mutex::new(());
    /// `LERTIVAINT_SYNC_*` env — paralel testlerde ud74/ud63 flake önleme.
    static SYNC_ENV_TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn reading_list_mvp() {
        let _guard = READING_LIST_TEST_LOCK
            .lock()
            .expect("reading list test lock");
        clear_reading_list();
        let e = add_reading_list_item("https://example.com/", "Example").unwrap();
        assert_eq!(e.title, "Example");
        assert_eq!(reading_list_items().len(), 1);
        clear_reading_list();
    }

    #[test]
    fn local_only_by_default() {
        let _g = SYNC_ENV_TEST_LOCK.lock().expect("sync env test lock");
        std::env::remove_var(ENV_SYNC_CLOUD);
        assert!(local_only_default());
    }

    #[test]
    fn ud74_auth_stub_hidden_when_local_first() {
        let _g = SYNC_ENV_TEST_LOCK.lock().expect("sync env test lock");
        std::env::remove_var(ENV_SYNC_CLOUD);
        let off = auth_stub_status();
        assert!(off.local_only_default);
        assert!(!off.ui_visible);
        set_user_cloud_sync(true, true).expect("cloud");
        let on = auth_stub_status();
        assert!(on.ui_visible);
        set_user_cloud_sync(false, false).expect("off");
        std::env::remove_var(ENV_SYNC_CLOUD);
    }

    #[test]
    fn ud63_cloud_sync_opt_in_requires_ack() {
        let _g = SYNC_ENV_TEST_LOCK.lock().expect("sync env test lock");
        std::env::remove_var(ENV_SYNC_CLOUD);
        assert_eq!(
            set_user_cloud_sync(true, false),
            Err(SyncUserError::CloudAckRequired)
        );
        set_user_cloud_sync(true, true).expect("enable");
        assert!(!local_only_default());
        set_user_cloud_sync(false, false).expect("disable");
        assert!(local_only_default());
        std::env::remove_var(ENV_SYNC_CLOUD);
    }

    #[test]
    fn b13_merge_shell_bookmarks_into_reading_list() {
        let _guard = READING_LIST_TEST_LOCK
            .lock()
            .expect("reading list test lock");
        clear_reading_list();
        let n = merge_shell_bookmarks_into_reading_list(&[
            ("https://bm1.example/".into(), "One".into()),
            ("https://bm2.example/".into(), "Two".into()),
        ]);
        assert_eq!(n, 2);
        let dup = merge_shell_bookmarks_into_reading_list(&[(
            "https://bm1.example/".into(),
            "Dup".into(),
        )]);
        assert_eq!(dup, 0);
        assert_eq!(reading_list_items().len(), 2);
        clear_reading_list();
    }

    #[test]
    fn gate_strict() {
        let _env = SYNC_ENV_TEST_LOCK.lock().expect("sync env test lock");
        let _guard = READING_LIST_TEST_LOCK
            .lock()
            .expect("reading list test lock");
        clear_reading_list();
        std::env::remove_var(ENV_SYNC_CLOUD);
        std::env::set_var(ENV_PWA, "1");
        std::env::set_var(ENV_PWA_ACK, "1");
        std::env::set_var(ENV_STRICT, "1");
        let gate = evaluate_sync_pwa_production_gate();
        assert!(gate.production_ready);
        assert!(gate.export_import_ready);
        std::env::remove_var(ENV_PWA);
        std::env::remove_var(ENV_PWA_ACK);
        std::env::remove_var(ENV_STRICT);
    }

    #[test]
    fn c13_sync_competitor_gate() {
        let _guard = READING_LIST_TEST_LOCK
            .lock()
            .expect("reading list test lock");
        clear_reading_list();
        let (imported, on_b) = simulate_two_profile_sync("c13-a", "c13-b").unwrap();
        assert_eq!(imported, 2);
        assert_eq!(on_b, 2);
        assert!(auth_stub_documented());
        assert!(c13_sync_depth_competitor_gate());
        clear_reading_list();
    }

    #[test]
    fn b13_two_profile_export_import() {
        let _guard = READING_LIST_TEST_LOCK
            .lock()
            .expect("reading list test lock");
        clear_reading_list();
        let (imported, on_b) = simulate_two_profile_sync("device-a", "device-b").unwrap();
        assert_eq!(imported, 2);
        assert_eq!(on_b, 2);
        clear_reading_list();
    }
}
