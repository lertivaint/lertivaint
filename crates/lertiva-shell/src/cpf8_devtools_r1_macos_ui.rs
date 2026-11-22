//! CPF-8 program R1 — dürüst macOS Ayarlar DevTools metni.

use serde::{Deserialize, Serialize};

pub const CPF8_DEVTOOLS_R1_FIELD_CONTRACT: &str = "cpf8-devtools-r1-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsR1MacosUiFixture {
    pub contract: String,
    pub settings_field_tier_honest_ui: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsR1MacosUiStatus {
    pub contract: String,
    pub settings_field_tier_honest_ui_ready: bool,
}

fn settings_field_tier_honest_ui_ready() -> bool {
    const JS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    const EN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/locales/en.ftl"
    ));
    const TR: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/locales/tr.ftl"
    ));
    JS.contains("cpf8DevToolsFieldTierLine")
        && JS.contains("cpf8DevToolsInspectLine")
        && JS.contains("cpf8DevToolsSecureLine")
        && JS.contains("cpf8DevToolsLocalhostLine")
        && JS.contains("cpf8DevToolsProductionGateLine")
        && JS.contains("cpf8DevToolsTechnicalLine")
        && JS.contains("dataset.cpf8DevToolsFieldR1")
        && EN.contains("shell-settings-devtools-field-summary")
        && TR.contains("shell-settings-devtools-tier-beta-daily")
        && TR.contains("shell-settings-devtools-inspect-ready")
}

pub fn cpf8_devtools_r1_macos_ui_fixture() -> Option<Cpf8DevToolsR1MacosUiFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf8-devtools-r1-macos-ui-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf8_devtools_r1_macos_ui_status() -> Cpf8DevToolsR1MacosUiStatus {
    let fixture = cpf8_devtools_r1_macos_ui_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF8_DEVTOOLS_R1_FIELD_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf8DevToolsR1MacosUiFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    Cpf8DevToolsR1MacosUiStatus {
        contract,
        settings_field_tier_honest_ui_ready: ready(|f| f.settings_field_tier_honest_ui)
            && settings_field_tier_honest_ui_ready(),
    }
}

pub fn cpf8_devtools_r1_field_ready() -> bool {
    let st = cpf8_devtools_r1_macos_ui_status();
    cpf8_devtools_r1_macos_ui_fixture()
        .is_some_and(|f| f.contract == CPF8_DEVTOOLS_R1_FIELD_CONTRACT)
        && st.settings_field_tier_honest_ui_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf8_devtools_r1_fixture_parses() {
        let f = cpf8_devtools_r1_macos_ui_fixture().expect("fixture");
        assert_eq!(f.contract, CPF8_DEVTOOLS_R1_FIELD_CONTRACT);
    }

    #[test]
    fn cpf8_devtools_r1_field_gate() {
        assert!(cpf8_devtools_r1_field_ready());
    }
}