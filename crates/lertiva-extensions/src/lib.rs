//! E10 — Enterprise extension surface (not a public extension store).

mod extensions_depth;
mod manifest;
mod mvp_api;
mod policy_list;

pub use extensions_depth::c10_extensions_depth_competitor_gate;
pub use manifest::{verify_rules_digest, ExtensionManifest, SignatureError};
pub use mvp_api::{
    action_fixture, content_script_ping_stub, load_mvp_smoke_extension,
    load_mvp_smoke_extension_d100, options_page_url, runtime_on_load_message,
    runtime_send_message_stub, set_tabs_query_shell_context, storage_local_roundtrip,
    storage_sync_roundtrip, tabs_query_active, tabs_query_active_fixture,
    tabs_query_uses_shell_context, tabs_send_message_stub, try_load_with_rules_digest,
    ActionFixture, ContentScriptFixture, LoadedMvpExtension, MvpLoadError, TabsFixture,
    D100_API_IDS, MVP_API_IDS,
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
    pub tabs_id: Option<u32>,
    pub tabs_from_shell: bool,
    pub runtime_message_echo: Option<String>,
    pub storage_sync_key: Option<String>,
    pub storage_sync_value: Option<String>,
    pub action_title: Option<String>,
    pub action_badge: Option<String>,
    pub options_page: Option<String>,
    pub tabs_message_echo: Option<String>,
    pub content_script_response: Option<String>,
    pub error: Option<String>,
}

fn empty_host_status(ack: bool, err: Option<String>) -> ExtensionRuntimeHostStatus {
    ExtensionRuntimeHostStatus {
        host_ready: false,
        sideload_acknowledged: ack,
        extension_id: None,
        runtime_on_load: None,
        storage_key: None,
        storage_value: None,
        tabs_active: None,
        tabs_url: None,
        tabs_id: None,
        tabs_from_shell: false,
        runtime_message_echo: None,
        storage_sync_key: None,
        storage_sync_value: None,
        action_title: None,
        action_badge: None,
        options_page: None,
        tabs_message_echo: None,
        content_script_response: None,
        error: err,
    }
}

/// UD7.2 — MVP host: runtime + storage + tabs (sideload onayı sonrası).
pub fn extension_runtime_host_status() -> ExtensionRuntimeHostStatus {
    let ack = sideload_acknowledged();
    if !ack {
        return empty_host_status(false, Some("sideload_ack_required".into()));
    }
    let ext = match load_mvp_smoke_extension_d100() {
        Ok(e) => e,
        Err(e) => return empty_host_status(true, Some(e.to_string())),
    };
    let runtime_on_load = runtime_on_load_message().ok();
    let storage = storage_local_roundtrip().ok();
    let sync = storage_sync_roundtrip().ok();
    let tabs = tabs_query_active().ok();
    let tabs_from_shell = tabs_query_uses_shell_context();
    let action = action_fixture().ok();
    let options = options_page_url().ok();
    let tab_id = tabs.as_ref().map(|t| t.tab_id).unwrap_or(1);
    let runtime_message_echo = runtime_send_message_stub(&ext.id, "host-ping").ok();
    let tabs_message_echo = tabs_send_message_stub(tab_id, "host-tab").ok();
    let content_script_response = content_script_ping_stub(tab_id)
        .ok()
        .map(|c| c.ping_response);
    let core_ready = runtime_on_load.is_some() && storage.is_some() && tabs.is_some();
    let depth_ready = sync.is_some()
        && action.is_some()
        && options.is_some()
        && runtime_message_echo.is_some()
        && tabs_message_echo.is_some()
        && content_script_response.is_some();
    ExtensionRuntimeHostStatus {
        host_ready: core_ready && depth_ready,
        sideload_acknowledged: true,
        extension_id: Some(ext.id),
        runtime_on_load,
        storage_key: storage.as_ref().map(|(k, _)| k.clone()),
        storage_value: storage.map(|(_, v)| v),
        tabs_active: tabs.as_ref().map(|t| t.active),
        tabs_url: tabs.as_ref().map(|t| t.url.clone()),
        tabs_id: tabs.as_ref().map(|t| t.tab_id),
        tabs_from_shell,
        runtime_message_echo,
        storage_sync_key: sync.as_ref().map(|(k, _)| k.clone()),
        storage_sync_value: sync.map(|(_, v)| v),
        action_title: action.as_ref().map(|a| a.default_title.clone()),
        action_badge: action.map(|a| a.badge_text),
        options_page: options,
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
        assert!(c10_extensions_depth_competitor_gate());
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
