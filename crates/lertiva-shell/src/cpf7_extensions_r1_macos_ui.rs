//! CPF-7 program R1 — dürüst macOS Ayarlar uzantı metni.

use serde::{Deserialize, Serialize};

pub const CPF7_EXTENSIONS_R1_FIELD_CONTRACT: &str = "cpf7-extensions-r1-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsR1MacosUiFixture {
    pub contract: String,
    pub settings_field_tier_honest_ui: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsR1MacosUiStatus {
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
    JS.contains("cpf7ExtensionsFieldTierLine")
        && JS.contains("cpf7ExtensionsGoldenLine")
        && JS.contains("cpf7ExtensionsMvpLine")
        && JS.contains("cpf7ExtensionsRuntimeHostLine")
        && JS.contains("cpf7ExtensionsProductionGateLine")
        && JS.contains("dataset.cpf7ExtensionsFieldR1")
        && EN.contains("shell-settings-extensions-field-summary")
        && TR.contains("shell-settings-extensions-tier-beta-daily")
        && TR.contains("shell-settings-extensions-golden-ready")
}

pub fn cpf7_extensions_r1_macos_ui_fixture() -> Option<Cpf7ExtensionsR1MacosUiFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7-extensions-r1-macos-ui-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7_extensions_r1_macos_ui_status() -> Cpf7ExtensionsR1MacosUiStatus {
    let fixture = cpf7_extensions_r1_macos_ui_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7_EXTENSIONS_R1_FIELD_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf7ExtensionsR1MacosUiFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    Cpf7ExtensionsR1MacosUiStatus {
        contract,
        settings_field_tier_honest_ui_ready: ready(|f| f.settings_field_tier_honest_ui)
            && settings_field_tier_honest_ui_ready(),
    }
}

pub fn cpf7_extensions_r1_field_ready() -> bool {
    let st = cpf7_extensions_r1_macos_ui_status();
    cpf7_extensions_r1_macos_ui_fixture()
        .is_some_and(|f| f.contract == CPF7_EXTENSIONS_R1_FIELD_CONTRACT)
        && st.settings_field_tier_honest_ui_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7_extensions_r1_fixture_parses() {
        let f = cpf7_extensions_r1_macos_ui_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7_EXTENSIONS_R1_FIELD_CONTRACT);
    }

    #[test]
    fn cpf7_extensions_r1_field_gate() {
        assert!(cpf7_extensions_r1_field_ready());
    }
}