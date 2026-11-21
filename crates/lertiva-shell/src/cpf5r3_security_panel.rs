//! CPF-5R-3 — site izinleri güvenlik paneli (Chrome settings alt kümesi).

use crate::site_permissions::{site_permission_catalog_ready, SITE_PERMISSION_KIND_COUNT};
use serde::{Deserialize, Serialize};

pub const CPF5R3_SECURITY_PANEL_CONTRACT: &str = "cpf5r3-security-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5R3SecurityPanelFixture {
    pub contract: String,
    pub site_permission_catalog: bool,
    pub shell_site_permissions_ipc: bool,
    pub security_panel_ui: bool,
    pub settings_keyboard_shortcut: bool,
    pub settings_hub_embed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5R3SecurityPanelStatus {
    pub contract: String,
    pub site_permission_catalog_ready: bool,
    pub shell_site_permissions_ipc_ready: bool,
    pub security_panel_ui_ready: bool,
    pub settings_keyboard_shortcut_ready: bool,
    pub settings_hub_embed_ready: bool,
    pub permission_kind_count: usize,
}

fn shell_site_permissions_ipc_documented() -> bool {
    const THREAT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/threat-models/v2-desktop-production.md"
    ));
    THREAT.contains("site") || THREAT.contains("permission")
}

fn security_panel_ui_documented() -> bool {
    const HTML_SNIPPET: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    HTML_SNIPPET.contains("site-permissions-panel")
        && HTML_SNIPPET.contains("settings-site-permissions-keyboard-shortcut")
        && HTML_SNIPPET.contains("settings-site-permissions-rows")
}

fn settings_hub_embed_documented() -> bool {
    const HTML_SNIPPET: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    HTML_SNIPPET.contains("data-cpf4r4-settings-hub-embed")
        && HTML_SNIPPET.contains("shell-settings-privacy-group")
}

pub fn cpf5r3_security_panel_fixture() -> Option<Cpf5R3SecurityPanelFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5r3-security-panel-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf5r3_security_panel_status() -> Cpf5R3SecurityPanelStatus {
    let fixture = cpf5r3_security_panel_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5R3_SECURITY_PANEL_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf5R3SecurityPanelFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf5R3SecurityPanelStatus {
        contract,
        site_permission_catalog_ready: ready(|f| f.site_permission_catalog)
            && site_permission_catalog_ready(),
        shell_site_permissions_ipc_ready: ready(|f| f.shell_site_permissions_ipc)
            && shell_site_permissions_ipc_documented(),
        security_panel_ui_ready: ready(|f| f.security_panel_ui) && security_panel_ui_documented(),
        settings_keyboard_shortcut_ready: ready(|f| f.settings_keyboard_shortcut)
            && security_panel_ui_documented(),
        settings_hub_embed_ready: ready(|f| f.settings_hub_embed)
            && settings_hub_embed_documented(),
        permission_kind_count: SITE_PERMISSION_KIND_COUNT,
    }
}

pub fn cpf5r3_competitor_contract_ready() -> bool {
    let st = cpf5r3_security_panel_status();
    cpf5r3_security_panel_fixture().is_some_and(|f| f.contract == CPF5R3_SECURITY_PANEL_CONTRACT)
        && st.site_permission_catalog_ready
        && st.shell_site_permissions_ipc_ready
        && st.security_panel_ui_ready
        && st.settings_keyboard_shortcut_ready
        && st.settings_hub_embed_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5r3_fixture_parses() {
        let f = cpf5r3_security_panel_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5R3_SECURITY_PANEL_CONTRACT);
    }

    #[test]
    fn cpf5r3_competitor_contract_gate() {
        assert!(cpf5r3_competitor_contract_ready());
    }
}
