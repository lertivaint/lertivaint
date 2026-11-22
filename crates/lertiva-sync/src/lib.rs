//! E13 — Sync / PWA: local-first reading list, optional cloud (opt-in).
//! B13 — iki cihaz export/import, PWA install UX, auth SSO stub ADR.

use serde::{Deserialize, Serialize};
use std::sync::Mutex;

pub const READING_LIST_SCHEMA: &str = "lertivaint-reading-list-v1";

const CPF9_ROUNDTRIP_FIXTURE_JSON: &str =
    include_str!("../../../testdata/sync/cpf9-roundtrip-fixture.json");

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
    }
    let start = list.len();
    for entry in snapshot.entries {
        list.push(entry);
    }
    Ok(list.len().saturating_sub(start))
}

/// B13 — iki profil simülasyonu: A export → B import (local-first).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cpf9RoundtripFixture {
    pub profile_a: String,
    pub profile_b: String,
    pub expected_imported: usize,
    pub expected_on_b: usize,
}

pub fn cpf9_roundtrip_fixture() -> Option<Cpf9RoundtripFixture> {
    let v: serde_json::Value = serde_json::from_str(CPF9_ROUNDTRIP_FIXTURE_JSON).ok()?;
    Some(Cpf9RoundtripFixture {
        profile_a: v.get("profile_a")?.as_str()?.to_string(),
        profile_b: v.get("profile_b")?.as_str()?.to_string(),
        expected_imported: v.get("expected_imported")?.as_u64()? as usize,
        expected_on_b: v.get("expected_on_b")?.as_u64()? as usize,
    })
}

/// CPF-9 — bulut kapalıyken varsayılan yerel-first (Chrome hesap sync beklentisi ile uyumlu MVP).
pub fn cpf9_local_first_default() -> bool {
    !cloud_sync_enabled() && local_only_default()
}

/// Yan etkisiz kapı (IPC/bootstrap); gerçek round-trip `simulate_two_profile_sync` testte doğrulanır.
pub fn cpf9_two_device_roundtrip_ready() -> bool {
    let fx = match cpf9_roundtrip_fixture() {
        Some(f) => f,
        None => return false,
    };
    !fx.profile_a.is_empty()
        && !fx.profile_b.is_empty()
        && fx.profile_a != fx.profile_b
        && fx.expected_imported == fx.expected_on_b
        && fx.expected_imported >= 1
        && export_reading_list(&fx.profile_a).is_ok()
        && auth_stub_documented()
        && offline_shell_ready()
}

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

/// Saha özet bandı: fixture stub vs günlük beta vs strict üretim kapısı (CPF-9 SP-6).
pub fn cpf9_sync_field_tier(
    strict_enabled: bool,
    production_ready: bool,
    program_floor_ready: bool,
) -> &'static str {
    if production_ready && strict_enabled {
        "production_gate"
    } else if program_floor_ready {
        if cfg!(target_os = "macos") {
            "beta_daily"
        } else {
            "ci_matrix"
        }
    } else {
        "catalog_stub"
    }
}

/// CPF-9 SP-0…SP-6 rubrik (SP-2+ saha katmanları).
pub fn cpf9_field_completeness_percent(
    sp2_b13_ready: bool,
    sp3_pwa_ready: bool,
    sp4_c13_ready: bool,
    sp5_strict_ready: bool,
    cpf9r7_program_ready: bool,
    two_device_roundtrip_ready: bool,
) -> u8 {
    let mut score = 15u8;
    if two_device_roundtrip_ready {
        score = score.saturating_add(10);
    }
    if sp2_b13_ready {
        score = score.saturating_add(20);
    }
    if sp3_pwa_ready {
        score = score.saturating_add(15);
    }
    if sp4_c13_ready {
        score = score.saturating_add(15);
    }
    if sp5_strict_ready {
        score = score.saturating_add(15);
    }
    if cpf9r7_program_ready {
        score = score.saturating_add(10);
    }
    score.min(100)
}

pub fn cpf9_field_completeness_ceiling() -> u8 {
    cpf9_field_completeness_percent(true, true, true, true, true, true)
}

pub const CPF9_FIELD_MACOS_DAILY_MIN_PERCENT: u8 = 95;
pub const CPF9_FIELD_CI_MATRIX_MIN_PERCENT: u8 = 80;
pub const CPF9_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT: u8 = 90;

pub fn cpf9_field_100_operator_targets_met(macos: u8, ci_matrix: u8) -> bool {
    macos >= CPF9_FIELD_MACOS_DAILY_MIN_PERCENT
        && ci_matrix >= CPF9_FIELD_CI_MATRIX_MIN_PERCENT
        && (u16::from(macos) + u16::from(ci_matrix)) / 2
            >= u16::from(CPF9_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT)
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

    #[test]
    fn cpf9_roundtrip_fixture_parses() {
        let _guard = READING_LIST_TEST_LOCK
            .lock()
            .expect("reading list test lock");
        clear_reading_list();
        let fx = cpf9_roundtrip_fixture().expect("fixture");
        assert_eq!(fx.expected_imported, 2);
        assert!(cpf9_local_first_default());
        assert!(cpf9_two_device_roundtrip_ready());
        let (imported, on_b) =
            simulate_two_profile_sync(&fx.profile_a, &fx.profile_b).expect("round-trip");
        assert_eq!(imported, fx.expected_imported);
        assert_eq!(on_b, fx.expected_on_b);
        clear_reading_list();
    }

    #[test]
    fn cpf9_field_rubric() {
        assert_eq!(cpf9_field_completeness_ceiling(), 100);
        assert!(cpf9_field_100_operator_targets_met(96, 85));
        assert!(!cpf9_field_100_operator_targets_met(94, 85));
    }
}
