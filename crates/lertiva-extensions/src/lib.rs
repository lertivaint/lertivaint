//! E10 — Enterprise extension surface (not a public extension store).

mod manifest;
mod mvp_api;
mod policy_list;

pub use manifest::{verify_rules_digest, ExtensionManifest, SignatureError};
pub use mvp_api::{
    load_mvp_smoke_extension, runtime_on_load_message, storage_local_roundtrip,
    tabs_query_active_fixture, try_load_with_rules_digest, LoadedMvpExtension, MvpLoadError,
    MVP_API_IDS,
};
pub use policy_list::{builtin_policy_list_entries, PolicyListAction, PolicyListEntry};

use serde::Serialize;

pub const ENTERPRISE_API_V1: &str = "enterprise-v1";
pub const BUILTIN_POLICY_LIST_ID: &str = "lertivaint.policy-list";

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

pub fn strict_enabled() -> bool {
    std::env::var("LERTIVAINT_EXTENSIONS_STRICT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn sideload_acknowledged() -> bool {
    std::env::var("LERTIVAINT_EXTENSION_SIDELOAD_ACK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// UD6.1 — kullanıcı sideload onayı (kurumsal panel).
pub fn set_sideload_acknowledged(acknowledged: bool) {
    if acknowledged {
        std::env::set_var("LERTIVAINT_EXTENSION_SIDELOAD_ACK", "1");
    } else {
        std::env::remove_var("LERTIVAINT_EXTENSION_SIDELOAD_ACK");
    }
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
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn ud61_sideload_ack_toggles_env() {
        let _guard = ENV_LOCK.lock().unwrap();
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
    fn gate_under_strict_env() {
        let _guard = ENV_LOCK.lock().unwrap();
        std::env::set_var("LERTIVAINT_EXTENSIONS_STRICT", "1");
        std::env::set_var("LERTIVAINT_EXTENSION_SIDELOAD_ACK", "1");
        let gate = evaluate_extensions_production_gate();
        assert!(gate.production_ready);
        std::env::remove_var("LERTIVAINT_EXTENSIONS_STRICT");
        std::env::remove_var("LERTIVAINT_EXTENSION_SIDELOAD_ACK");
    }
}
