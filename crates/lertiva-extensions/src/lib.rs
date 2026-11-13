//! E10 — Enterprise extension surface (not a public extension store).

mod manifest;
mod mvp_api;
mod policy_list;

pub use manifest::{verify_rules_digest, ExtensionManifest, SignatureError};
pub use mvp_api::{
    content_script_ping_stub, load_mvp_smoke_extension, runtime_on_load_message,
    runtime_send_message_stub, storage_local_roundtrip, tabs_query_active_fixture,
    tabs_send_message_stub, try_load_with_rules_digest, ContentScriptFixture, LoadedMvpExtension,
    MvpLoadError, MVP_API_IDS,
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
    pub runtime_message_echo: Option<String>,
    pub tabs_message_echo: Option<String>,
    pub content_script_response: Option<String>,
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
            runtime_message_echo: None,
            tabs_message_echo: None,
            content_script_response: None,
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
                runtime_message_echo: None,
                tabs_message_echo: None,
                content_script_response: None,
                error: Some(e.to_string()),
            };
        }
    };
    let runtime_on_load = runtime_on_load_message().ok();
    let runtime_message_echo = runtime_send_message_stub(&ext.id, "ping").ok();
    let storage = storage_local_roundtrip().ok();
    let tabs = tabs_query_active_fixture().ok();
    let tab_id = tabs.as_ref().map(|t| t.tab_id).unwrap_or(0);
    let tabs_message_echo = tabs_send_message_stub(tab_id, "ping").ok();
    let content_script_response = content_script_ping_stub(tab_id)
        .ok()
        .map(|f| f.ping_response);
    ExtensionRuntimeHostStatus {
        host_ready: runtime_on_load.is_some()
            && storage.is_some()
            && tabs.is_some()
            && tabs_message_echo.is_some()
            && content_script_response.is_some(),
        sideload_acknowledged: true,
        extension_id: Some(ext.id),
        runtime_on_load,
        storage_key: storage.as_ref().map(|(k, _)| k.clone()),
        storage_value: storage.map(|(_, v)| v),
        tabs_active: tabs.as_ref().map(|t| t.active),
        tabs_url: tabs.map(|t| t.url),
        runtime_message_echo,
        tabs_message_echo,
        content_script_response,
        error: None,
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
    fn cplus10_runtime_send_message_stub() {
        let ext = load_mvp_smoke_extension().expect("load");
        let echo = runtime_send_message_stub(&ext.id, "ping").expect("send");
        assert_eq!(echo, "echo:ping");
        assert!(runtime_send_message_stub("other", "ping").is_err());
    }

    #[test]
    fn cplus102_tabs_and_content_script_stub() {
        let tab = tabs_query_active_fixture().expect("tab");
        let tab_echo = tabs_send_message_stub(tab.tab_id, "hi").expect("tabs msg");
        assert_eq!(tab_echo, "tab-echo:hi");
        assert!(tabs_send_message_stub(99, "hi").is_err());
        let cs = content_script_ping_stub(tab.tab_id).expect("content");
        assert_eq!(cs.ping_response, "content-script-ready");
        assert!(cs.js.contains("content-smoke"));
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

    #[test]
    fn ud72_runtime_host_after_sideload_ack() {
        let _guard = ENV_LOCK.lock().unwrap();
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
}
