//! E10 — Enterprise extension surface (not a public extension store).

mod manifest;
mod policy_list;

pub use manifest::{verify_rules_digest, ExtensionManifest, SignatureError};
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

    #[test]
    fn builtin_policy_list_non_empty() {
        assert!(!builtin_policy_list_entries().is_empty());
    }

    #[test]
    fn gate_under_strict_env() {
        std::env::set_var("LERTIVAINT_EXTENSIONS_STRICT", "1");
        std::env::set_var("LERTIVAINT_EXTENSION_SIDELOAD_ACK", "1");
        let gate = evaluate_extensions_production_gate();
        assert!(gate.production_ready);
        std::env::remove_var("LERTIVAINT_EXTENSIONS_STRICT");
        std::env::remove_var("LERTIVAINT_EXTENSION_SIDELOAD_ACK");
    }
}
