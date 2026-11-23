//! CPF-12 program R1 — dürüst macOS Ayarlar mobil metni.

use serde::{Deserialize, Serialize};

pub const CPF12_MOBILE_R1_FIELD_CONTRACT: &str = "cpf12-mobile-r1-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf12MobileR1MacosUiFixture {
    pub contract: String,
    pub settings_field_tier_honest_ui: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf12MobileR1MacosUiStatus {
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
    JS.contains("cpf12MobileFieldTierLine")
        && JS.contains("cpf12MobileMvpLine")
        && JS.contains("pushCpf12MobileSettingsLines")
        && JS.contains("dataset.cpf12MobileFieldR1")
        && EN.contains("shell-settings-mobile-field-summary")
        && TR.contains("shell-settings-mobile-tier-beta-daily")
        && TR.contains("shell-settings-mobile-mvp-ready")
}

pub fn cpf12_mobile_r1_macos_ui_fixture() -> Option<Cpf12MobileR1MacosUiFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf12-mobile-r1-macos-ui-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf12_mobile_r1_macos_ui_status() -> Cpf12MobileR1MacosUiStatus {
    let fixture = cpf12_mobile_r1_macos_ui_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF12_MOBILE_R1_FIELD_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf12MobileR1MacosUiFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    Cpf12MobileR1MacosUiStatus {
        contract,
        settings_field_tier_honest_ui_ready: ready(|f| f.settings_field_tier_honest_ui)
            && settings_field_tier_honest_ui_ready(),
    }
}

pub fn cpf12_mobile_r1_field_ready() -> bool {
    let st = cpf12_mobile_r1_macos_ui_status();
    cpf12_mobile_r1_macos_ui_fixture()
        .is_some_and(|f| f.contract == CPF12_MOBILE_R1_FIELD_CONTRACT)
        && st.settings_field_tier_honest_ui_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf12_mobile_r1_fixture_parses() {
        let f = cpf12_mobile_r1_macos_ui_fixture().expect("fixture");
        assert_eq!(f.contract, CPF12_MOBILE_R1_FIELD_CONTRACT);
    }

    #[test]
    fn cpf12_mobile_r1_field_gate() {
        assert!(cpf12_mobile_r1_field_ready());
    }
}