//! E10 — Enterprise extension surface (not a public extension store).

mod manifest;
mod mvp_api;
mod policy_list;

pub use manifest::{verify_rules_digest, ExtensionManifest, SignatureError};
pub use mvp_api::{
    load_mvp_smoke_extension, runtime_on_load_message, set_tabs_query_shell_context,
    storage_local_roundtrip, tabs_query_active, tabs_query_active_fixture,
    tabs_query_uses_shell_context, try_load_with_rules_digest, LoadedMvpExtension, MvpLoadError,
    TabsFixture, MVP_API_IDS,
};
pub use policy_list::{builtin_policy_list_entries, PolicyListAction, PolicyListEntry};

use serde::Serialize;

pub const ENTERPRISE_API_V1: &str = "enterprise-v1";
pub const BUILTIN_POLICY_LIST_ID: &str = "lertivaint.policy-list";
/// CPF-7 competitor golden manifest hedefi (`verify-cpf7-extensions-mv3.mjs`).
pub const CPF7_REFERENCE_GOLDEN_COUNT: usize = 5;
/// CPF-7 EX-2 — ayarlar + persist önceliği (`ShellSettings.production_extensions_enabled`).
pub const PRODUCTION_EXTENSIONS_PREF_ENV: &str = "LERTIVAINT_PRODUCTION_EXTENSIONS";

const CPF7_REFERENCE_GOLDEN_JSON: &str =
    include_str!("../../../testdata/extensions/cpf7-reference-golden.json");

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ExtensionsProductionGate {
    pub enterprise_api: String,
    pub builtin_policy_list_loaded: bool,
    pub signature_valid: bool,
    pub sideload_acknowledged: bool,
    pub store_disabled: bool,
    pub strict_enabled: bool,
    pub production_ready: bool,
}

/// Ayarlar paneli + persist; EX-2 dmg varsayılan açık.
pub fn production_extensions_preference_enabled() -> bool {
    std::env::var(PRODUCTION_EXTENSIONS_PREF_ENV)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(true)
}

/// Explorer sürecine ayar yaz (`shell_update_settings` / persist yükleme).
pub fn sync_production_extensions_process_env(enabled: bool) {
    std::env::set_var(
        PRODUCTION_EXTENSIONS_PREF_ENV,
        if enabled { "1" } else { "0" },
    );
    std::env::set_var(
        "LERTIVAINT_EXTENSIONS_STRICT",
        if enabled { "1" } else { "0" },
    );
    std::env::set_var(
        "LERTIVAINT_EXTENSION_SIDELOAD_ACK",
        if enabled { "1" } else { "0" },
    );
}

pub fn strict_enabled() -> bool {
    std::env::var("LERTIVAINT_EXTENSIONS_STRICT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or_else(|_| production_extensions_preference_enabled())
}

pub fn sideload_acknowledged() -> bool {
    std::env::var("LERTIVAINT_EXTENSION_SIDELOAD_ACK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or_else(|_| production_extensions_preference_enabled())
}

/// UD6.1 — kullanıcı sideload onayı (kurumsal panel).
pub fn set_sideload_acknowledged(acknowledged: bool) {
    if acknowledged {
        std::env::set_var("LERTIVAINT_EXTENSION_SIDELOAD_ACK", "1");
    } else {
        std::env::remove_var("LERTIVAINT_EXTENSION_SIDELOAD_ACK");
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ExtensionRuntimeHostStatus {
    pub host_ready: bool,
    pub sideload_acknowledged: bool,
    pub extension_id: Option<String>,
    pub runtime_on_load: Option<String>,
    pub storage_key: Option<String>,
    pub storage_value: Option<String>,
    pub tabs_active: Option<bool>,
    pub tabs_url: Option<String>,
    pub tabs_id: Option<u32>,
    pub tabs_from_shell: bool,
    pub error: Option<String>,
}

/// UD7.2 — MVP host: runtime + storage + tabs (sideload onayı sonrası).
pub fn extension_runtime_host_status() -> ExtensionRuntimeHostStatus {
    let ack = sideload_acknowledged();
    if !ack {
        return ExtensionRuntimeHostStatus {
            host_ready: false,
            sideload_acknowledged: false,
            extension_id: None,
            runtime_on_load: None,
            storage_key: None,
            storage_value: None,
            tabs_active: None,
            tabs_url: None,
            tabs_id: None,
            tabs_from_shell: false,
            error: Some("sideload_ack_required".into()),
        };
    }
    let ext = match load_mvp_smoke_extension() {
        Ok(e) => e,
        Err(e) => {
            return ExtensionRuntimeHostStatus {
                host_ready: false,
                sideload_acknowledged: true,
                extension_id: None,
                runtime_on_load: None,
                storage_key: None,
                storage_value: None,
                tabs_active: None,
                tabs_url: None,
                tabs_id: None,
                tabs_from_shell: false,
                error: Some(e.to_string()),
            };
        }
    };
    let runtime_on_load = runtime_on_load_message().ok();
    let storage = storage_local_roundtrip().ok();
    let tabs = tabs_query_active().ok();
    let tabs_from_shell = tabs_query_uses_shell_context();
    ExtensionRuntimeHostStatus {
        host_ready: runtime_on_load.is_some() && storage.is_some() && tabs.is_some(),
        sideload_acknowledged: true,
        extension_id: Some(ext.id),
        runtime_on_load,
        storage_key: storage.as_ref().map(|(k, _)| k.clone()),
        storage_value: storage.map(|(_, v)| v),
        tabs_active: tabs.as_ref().map(|t| t.active),
        tabs_url: tabs.as_ref().map(|t| t.url.clone()),
        tabs_id: tabs.as_ref().map(|t| t.tab_id),
        tabs_from_shell,
        error: None,
    }
}

pub fn cpf7_reference_golden_ids() -> Vec<String> {
    serde_json::from_str::<serde_json::Value>(CPF7_REFERENCE_GOLDEN_JSON)
        .ok()
        .and_then(|v| v.get("extension_ids").cloned())
        .and_then(|a| {
            a.as_array().map(|arr| {
                arr.iter()
                    .filter_map(|u| u.as_str().map(String::from))
                    .collect()
            })
        })
        .unwrap_or_default()
}

pub fn cpf7_mv3_api_subset_ready() -> bool {
    MVP_API_IDS.len() >= 3 && load_mvp_smoke_extension().is_ok()
}

/// Saha özet bandı: günlük beta sideload vs strict üretim kapısı.
pub fn extensions_field_tier(
    strict_enabled: bool,
    production_ready: bool,
    mv3_subset_ready: bool,
) -> &'static str {
    if production_ready && strict_enabled {
        "production_gate"
    } else if mv3_subset_ready {
        if cfg!(target_os = "macos") {
            "beta_daily"
        } else {
            "ci_matrix"
        }
    } else {
        "policy_stub"
    }
}

/// CPF-7 program R0 rubrik (~45–65 beta Intel günlük sürücü).
#[allow(clippy::too_many_arguments)]
pub fn cpf7_field_completeness_percent(
    reference_golden_five_ready: bool,
    mv3_mvp_api_floor_ready: bool,
    mvp_smoke_script_ready: bool,
    runtime_host_ipc_ready: bool,
    rules_digest_gate_ready: bool,
    sideload_panel_bindings_ready: bool,
    golden_five_manifests_ready: bool,
    production_gate_ready: bool,
) -> u8 {
    let mut score = 15u8;
    if reference_golden_five_ready {
        score = score.saturating_add(10);
    }
    if mv3_mvp_api_floor_ready {
        score = score.saturating_add(10);
    }
    if mvp_smoke_script_ready {
        score = score.saturating_add(10);
    }
    if runtime_host_ipc_ready {
        score = score.saturating_add(10);
    }
    if rules_digest_gate_ready {
        score = score.saturating_add(10);
    }
    if sideload_panel_bindings_ready {
        score = score.saturating_add(10);
    }
    if golden_five_manifests_ready {
        score = score.saturating_add(15);
    }
    if production_gate_ready {
        score = score.saturating_add(10);
    }
    score.min(100)
}

/// EX-6 — rubrik tavanı (saha %100 hedef).
pub fn cpf7_field_completeness_ceiling() -> u8 {
    cpf7_field_completeness_percent(true, true, true, true, true, true, true, true)
}

/// macOS günlük dmg signoff eşiği (EX-6.2).
pub const CPF7_FIELD_MACOS_DAILY_MIN_PERCENT: u8 = 95;

/// Linux/CI matrix rubrik tabanı (non-mac).
pub const CPF7_FIELD_CI_MATRIX_MIN_PERCENT: u8 = 80;

/// İki platform ortalaması (EX-6 çapraz kontrol).
pub const CPF7_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT: u8 = 90;

pub fn cpf7_field_100_operator_targets_met(macos: u8, ci_matrix: u8) -> bool {
    macos >= CPF7_FIELD_MACOS_DAILY_MIN_PERCENT
        && ci_matrix >= CPF7_FIELD_CI_MATRIX_MIN_PERCENT
        && (u16::from(macos) + u16::from(ci_matrix)) / 2
            >= u16::from(CPF7_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT)
}

pub fn evaluate_extensions_production_gate() -> ExtensionsProductionGate {
    let entries = builtin_policy_list_entries();
    let builtin_policy_list_loaded = !entries.is_empty();
    let signature_valid = policy_list::builtin_signature_valid();
    let sideload_acknowledged = sideload_acknowledged();
    let store_disabled = true;
    let strict_enabled = strict_enabled();
    let production_ready = strict_enabled
        && builtin_policy_list_loaded
        && signature_valid
        && sideload_acknowledged
        && store_disabled;
    ExtensionsProductionGate {
        enterprise_api: ENTERPRISE_API_V1.into(),
        builtin_policy_list_loaded,
        signature_valid,
        sideload_acknowledged,
        store_disabled,
        strict_enabled,
        production_ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::SignatureError;
    use serde::Deserialize;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn ud61_sideload_ack_toggles_env() {
        let _guard = ENV_LOCK.lock().unwrap();
        std::env::set_var(PRODUCTION_EXTENSIONS_PREF_ENV, "0");
        std::env::remove_var("LERTIVAINT_EXTENSION_SIDELOAD_ACK");
        set_sideload_acknowledged(true);
        assert!(sideload_acknowledged());
        set_sideload_acknowledged(false);
        assert!(!sideload_acknowledged());
    }

    #[test]
    fn builtin_policy_list_non_empty() {
        assert!(!builtin_policy_list_entries().is_empty());
    }

    #[test]
    fn b10_mvp_extension_load_and_apis() {
        let ext = load_mvp_smoke_extension().expect("load");
        assert_eq!(ext.id, "lertivaint.mvp-smoke");
        assert!(!builtin_policy_list_entries().is_empty());
        let (k, v) = storage_local_roundtrip().expect("storage");
        assert_eq!(k, "mvp_smoke_key");
        assert_eq!(v, "mvp_smoke_value");
        assert_eq!(runtime_on_load_message().expect("runtime"), "mvp-ready");
        let tab = tabs_query_active_fixture().expect("tabs");
        assert!(tab.active);
    }

    #[test]
    fn b10_rejects_corrupt_rules_signature() {
        let err = try_load_with_rules_digest("0".repeat(64).as_str()).unwrap_err();
        assert!(matches!(
            err,
            MvpLoadError::Signature(SignatureError::DigestMismatch)
        ));
    }

    #[test]
    fn c10_extensions_competitor_gate() {
        assert!(MVP_API_IDS.len() >= 3);
        assert!(load_mvp_smoke_extension().is_ok());
    }

    #[test]
    fn cpf7_reference_golden_manifests_on_disk() {
        #[derive(Deserialize)]
        struct GoldenManifestEntry {
            id: String,
            manifest_path: String,
        }
        #[derive(Deserialize)]
        struct GoldenManifestIndex {
            entries: Vec<GoldenManifestEntry>,
        }
        const INDEX_JSON: &str =
            include_str!("../../../testdata/extensions/cpf7-reference-golden-manifests.json");
        let index: GoldenManifestIndex = serde_json::from_str(INDEX_JSON).expect("manifest index");
        let golden = cpf7_reference_golden_ids();
        assert_eq!(index.entries.len(), CPF7_REFERENCE_GOLDEN_COUNT);
        assert_eq!(golden.len(), CPF7_REFERENCE_GOLDEN_COUNT);
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for entry in index.entries {
            assert!(
                golden.iter().any(|g| g == &entry.id),
                "unexpected id {}",
                entry.id
            );
            let manifest_path = root.join(&entry.manifest_path);
            let raw = std::fs::read_to_string(&manifest_path)
                .unwrap_or_else(|e| panic!("read {}: {e}", entry.manifest_path));
            let manifest: ExtensionManifest = serde_json::from_str(&raw).expect("manifest json");
            assert_eq!(manifest.id, entry.id);
            assert!(!manifest.store);
            let rules_path = manifest_path
                .parent()
                .expect("manifest parent")
                .join(&manifest.rules_file);
            let rules = std::fs::read(&rules_path).expect("rules file");
            verify_rules_digest(&rules, &manifest.rules_sha256_hex).expect("rules digest");
        }
    }

    #[test]
    fn cpf7_reference_golden_meets_plan_count() {
        let ids = cpf7_reference_golden_ids();
        assert_eq!(ids.len(), CPF7_REFERENCE_GOLDEN_COUNT);
        assert!(ids.iter().any(|id| id == "lertivaint.mvp-smoke"));
    }

    #[test]
    fn gate_under_strict_env() {
        let _guard = ENV_LOCK.lock().unwrap();
        std::env::set_var("LERTIVAINT_EXTENSIONS_STRICT", "1");
        std::env::set_var("LERTIVAINT_EXTENSION_SIDELOAD_ACK", "1");
        let gate = evaluate_extensions_production_gate();
        assert!(gate.production_ready);
        std::env::remove_var("LERTIVAINT_EXTENSIONS_STRICT");
        std::env::remove_var("LERTIVAINT_EXTENSION_SIDELOAD_ACK");
        sync_production_extensions_process_env(false);
    }

    #[test]
    fn ex2_production_extensions_pref_defaults_strict() {
        let _guard = ENV_LOCK.lock().unwrap();
        std::env::remove_var("LERTIVAINT_EXTENSIONS_STRICT");
        std::env::remove_var("LERTIVAINT_EXTENSION_SIDELOAD_ACK");
        std::env::remove_var(PRODUCTION_EXTENSIONS_PREF_ENV);
        assert!(production_extensions_preference_enabled());
        assert!(strict_enabled());
        sync_production_extensions_process_env(false);
        assert!(!strict_enabled());
        sync_production_extensions_process_env(true);
        assert!(strict_enabled());
        assert!(sideload_acknowledged());
    }

    #[test]
    fn b10_tabs_query_prefers_shell_context() {
        set_tabs_query_shell_context(Some(TabsFixture {
            active: true,
            url: "https://shell-b10.example/".into(),
            tab_id: 42,
        }));
        let tab = tabs_query_active().expect("tabs");
        assert_eq!(tab.tab_id, 42);
        assert!(tabs_query_uses_shell_context());
        set_tabs_query_shell_context(None);
        let fixture = tabs_query_active_fixture().expect("fixture");
        let tab2 = tabs_query_active().expect("tabs2");
        assert_eq!(tab2.url, fixture.url);
        assert!(!tabs_query_uses_shell_context());
    }

    #[test]
    fn ud72_runtime_host_after_sideload_ack() {
        let _guard = ENV_LOCK.lock().unwrap();
        std::env::set_var(PRODUCTION_EXTENSIONS_PREF_ENV, "0");
        std::env::remove_var("LERTIVAINT_EXTENSION_SIDELOAD_ACK");
        let blocked = extension_runtime_host_status();
        assert!(!blocked.host_ready);
        assert_eq!(blocked.error.as_deref(), Some("sideload_ack_required"));
        set_sideload_acknowledged(true);
        let host = extension_runtime_host_status();
        assert!(host.host_ready);
        assert_eq!(host.runtime_on_load.as_deref(), Some("mvp-ready"));
        set_sideload_acknowledged(false);
    }

    #[test]
    fn cpf7_field_tier_and_rubric_defaults() {
        let tier = extensions_field_tier(false, false, true);
        assert!(tier == "beta_daily" || tier == "ci_matrix");
        let pct = cpf7_field_completeness_percent(true, true, true, true, true, true, true, true);
        assert_eq!(pct, 100);
        let low =
            cpf7_field_completeness_percent(false, false, false, false, false, false, false, false);
        assert_eq!(low, 15);
    }

    #[test]
    fn ex6_field_completeness_ceiling_is_100() {
        assert_eq!(cpf7_field_completeness_ceiling(), 100);
    }

    #[test]
    fn ex6_field_100_operator_targets() {
        assert!(cpf7_field_100_operator_targets_met(96, 85));
        assert!(!cpf7_field_100_operator_targets_met(94, 85));
    }
}
