//! B10 — MV3 alt küme + C10 D100 derinlik (`runtime`, `storage`, `tabs`, `action`).

use serde::{Deserialize, Serialize};
use std::sync::Mutex;

use crate::manifest::{verify_rules_digest, ExtensionManifest, SignatureError};
use crate::ENTERPRISE_API_V1;

pub const MVP_API_IDS: &[&str] = &["runtime", "storage.local", "tabs.query"];

/// C10 ölçek D — genişletilmiş MV3 yüzey (sideload / kurumsal).
pub const D100_API_IDS: &[&str] = &[
    "runtime.sendMessage",
    "storage.sync",
    "tabs.sendMessage",
    "contentScript",
    "action",
    "optionsPage",
];

const MVP_MANIFEST: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../extensions/builtin/mvp-smoke/manifest.json"
));
const MVP_PAYLOAD: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../extensions/builtin/mvp-smoke/storage.json"
));

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoadedMvpExtension {
    pub id: String,
    pub capabilities: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct MvpPayload {
    storage_local: std::collections::BTreeMap<String, String>,
    storage_sync: std::collections::BTreeMap<String, String>,
    runtime_on_load: String,
    runtime_message_echo: String,
    tabs_query_fixture: TabsFixture,
    content_script_fixture: ContentScriptFixture,
    action_fixture: ActionFixture,
    options_page: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TabsFixture {
    pub active: bool,
    pub url: String,
    pub tab_id: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ContentScriptFixture {
    pub matches: Vec<String>,
    pub js: String,
    pub ping_response: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ActionFixture {
    pub default_title: String,
    pub badge_text: String,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum MvpLoadError {
    #[error("signature: {0}")]
    Signature(#[from] SignatureError),
    #[error("manifest invalid")]
    Manifest,
    #[error("missing capability {0}")]
    MissingCapability(String),
}

fn require_capabilities(manifest: &ExtensionManifest, ids: &[&str]) -> Result<(), MvpLoadError> {
    for cap in ids {
        if !manifest.capabilities.iter().any(|c| c == cap) {
            return Err(MvpLoadError::MissingCapability((*cap).into()));
        }
    }
    Ok(())
}

fn payload() -> Result<MvpPayload, MvpLoadError> {
    serde_json::from_str(MVP_PAYLOAD).map_err(|_| MvpLoadError::Manifest)
}

pub fn load_mvp_smoke_extension() -> Result<LoadedMvpExtension, MvpLoadError> {
    let manifest: ExtensionManifest =
        serde_json::from_str(MVP_MANIFEST).map_err(|_| MvpLoadError::Manifest)?;
    if manifest.api != ENTERPRISE_API_V1 || manifest.store {
        return Err(MvpLoadError::Manifest);
    }
    verify_rules_digest(MVP_PAYLOAD.as_bytes(), &manifest.rules_sha256_hex)?;
    require_capabilities(&manifest, MVP_API_IDS)?;
    Ok(LoadedMvpExtension {
        id: manifest.id,
        capabilities: manifest.capabilities,
    })
}

pub fn load_mvp_smoke_extension_d100() -> Result<LoadedMvpExtension, MvpLoadError> {
    let manifest: ExtensionManifest =
        serde_json::from_str(MVP_MANIFEST).map_err(|_| MvpLoadError::Manifest)?;
    if manifest.api != ENTERPRISE_API_V1 || manifest.store {
        return Err(MvpLoadError::Manifest);
    }
    verify_rules_digest(MVP_PAYLOAD.as_bytes(), &manifest.rules_sha256_hex)?;
    require_capabilities(&manifest, MVP_API_IDS)?;
    require_capabilities(&manifest, D100_API_IDS)?;
    Ok(LoadedMvpExtension {
        id: manifest.id,
        capabilities: manifest.capabilities,
    })
}

pub fn try_load_with_rules_digest(expected_hex: &str) -> Result<LoadedMvpExtension, MvpLoadError> {
    let manifest: ExtensionManifest =
        serde_json::from_str(MVP_MANIFEST).map_err(|_| MvpLoadError::Manifest)?;
    verify_rules_digest(MVP_PAYLOAD.as_bytes(), expected_hex)?;
    require_capabilities(&manifest, MVP_API_IDS)?;
    Ok(LoadedMvpExtension {
        id: manifest.id,
        capabilities: manifest.capabilities,
    })
}

pub fn storage_local_roundtrip() -> Result<(String, String), MvpLoadError> {
    let _ext = load_mvp_smoke_extension()?;
    let payload = payload()?;
    let key = "mvp_smoke_key".to_string();
    let value = payload
        .storage_local
        .get(&key)
        .cloned()
        .ok_or(MvpLoadError::Manifest)?;
    Ok((key, value))
}

pub fn storage_sync_roundtrip() -> Result<(String, String), MvpLoadError> {
    let _ext = load_mvp_smoke_extension_d100()?;
    let payload = payload()?;
    let key = "sync_smoke_key".to_string();
    let value = payload
        .storage_sync
        .get(&key)
        .cloned()
        .ok_or(MvpLoadError::Manifest)?;
    Ok((key, value))
}

pub fn runtime_on_load_message() -> Result<String, MvpLoadError> {
    let _ext = load_mvp_smoke_extension()?;
    Ok(payload()?.runtime_on_load)
}

static TABS_QUERY_SHELL: Mutex<Option<TabsFixture>> = Mutex::new(None);

/// B10 — kabuk aktif sekmesini uzantı host’a bildirir (Tauri); yoksa fixture.
pub fn set_tabs_query_shell_context(tab: Option<TabsFixture>) {
    if let Ok(mut slot) = TABS_QUERY_SHELL.lock() {
        *slot = tab;
    }
}

pub fn tabs_query_active_fixture() -> Result<TabsFixture, MvpLoadError> {
    let _ext = load_mvp_smoke_extension()?;
    Ok(payload()?.tabs_query_fixture)
}

pub fn action_fixture() -> Result<ActionFixture, MvpLoadError> {
    let _ext = load_mvp_smoke_extension_d100()?;
    Ok(payload()?.action_fixture)
}

pub fn options_page_url() -> Result<String, MvpLoadError> {
    let _ext = load_mvp_smoke_extension_d100()?;
    Ok(payload()?.options_page)
}

pub fn runtime_send_message_stub(
    extension_id: &str,
    message: &str,
) -> Result<String, MvpLoadError> {
    let ext = load_mvp_smoke_extension_d100()?;
    if extension_id != ext.id {
        return Err(MvpLoadError::Manifest);
    }
    let msg = message.trim();
    if msg.is_empty() {
        return Err(MvpLoadError::Manifest);
    }
    let echo = payload()?.runtime_message_echo;
    Ok(format!("{echo}:echo:{msg}"))
}

pub fn tabs_send_message_stub(tab_id: u32, message: &str) -> Result<String, MvpLoadError> {
    let tab = tabs_query_active_fixture()?;
    if tab_id != tab.tab_id {
        return Err(MvpLoadError::Manifest);
    }
    let msg = message.trim();
    if msg.is_empty() {
        return Err(MvpLoadError::Manifest);
    }
    Ok(format!("tab-echo:{msg}"))
}

pub fn content_script_ping_stub(tab_id: u32) -> Result<ContentScriptFixture, MvpLoadError> {
    let tab = tabs_query_active_fixture()?;
    if tab_id != tab.tab_id {
        return Err(MvpLoadError::Manifest);
    }
    let _ext = load_mvp_smoke_extension_d100()?;
    Ok(payload()?.content_script_fixture)
}

pub fn tabs_query_uses_shell_context() -> bool {
    TABS_QUERY_SHELL
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|_| true))
        .unwrap_or(false)
}

/// `tabs.query` — önce kabuk bağlamı, yoksa imzalı MVP fixture (unit test / headless).
pub fn tabs_query_active() -> Result<TabsFixture, MvpLoadError> {
    let _ext = load_mvp_smoke_extension()?;
    if let Ok(guard) = TABS_QUERY_SHELL.lock() {
        if let Some(tab) = guard.clone() {
            return Ok(tab);
        }
    }
    tabs_query_active_fixture()
}
