//! CPF-11 program R1 — dürüst macOS Ayarlar Lertiva metni.

use serde::{Deserialize, Serialize};

pub const CPF11_LERTIVA_R1_FIELD_CONTRACT: &str = "cpf11-lertiva-r1-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf11LertivaR1MacosUiFixture {
    pub contract: String,
    pub settings_field_tier_honest_ui: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf11LertivaR1MacosUiStatus {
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
    JS.contains("cpf11LertivaFieldTierLine")
        && JS.contains("cpf11LertivaProductsLine")
        && JS.contains("pushCpf11LertivaSettingsLines")
        && JS.contains("dataset.cpf11LertivaFieldR1")
        && EN.contains("shell-settings-lertiva-field-summary")
        && TR.contains("shell-settings-lertiva-tier-beta-daily")
        && TR.contains("shell-settings-lertiva-products-ready")
}

pub fn cpf11_lertiva_r1_macos_ui_fixture() -> Option<Cpf11LertivaR1MacosUiFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf11-lertiva-r1-macos-ui-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf11_lertiva_r1_macos_ui_status() -> Cpf11LertivaR1MacosUiStatus {
    let fixture = cpf11_lertiva_r1_macos_ui_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF11_LERTIVA_R1_FIELD_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf11LertivaR1MacosUiFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    Cpf11LertivaR1MacosUiStatus {
        contract,
        settings_field_tier_honest_ui_ready: ready(|f| f.settings_field_tier_honest_ui)
            && settings_field_tier_honest_ui_ready(),
    }
}

pub fn cpf11_lertiva_r1_field_ready() -> bool {
    let st = cpf11_lertiva_r1_macos_ui_status();
    cpf11_lertiva_r1_macos_ui_fixture()
        .is_some_and(|f| f.contract == CPF11_LERTIVA_R1_FIELD_CONTRACT)
        && st.settings_field_tier_honest_ui_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf11_lertiva_r1_fixture_parses() {
        let f = cpf11_lertiva_r1_macos_ui_fixture().expect("fixture");
        assert_eq!(f.contract, CPF11_LERTIVA_R1_FIELD_CONTRACT);
    }

    #[test]
    fn cpf11_lertiva_r1_field_gate() {
        assert!(cpf11_lertiva_r1_field_ready());
    }
}