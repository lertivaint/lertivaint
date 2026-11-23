//! CPF-10 program R1 — dürüst macOS Ayarlar dağıtım metni.

use serde::{Deserialize, Serialize};

pub const CPF10_DISTRIBUTION_R1_FIELD_CONTRACT: &str = "cpf10-distribution-r1-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf10DistributionR1MacosUiFixture {
    pub contract: String,
    pub settings_field_tier_honest_ui: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf10DistributionR1MacosUiStatus {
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
    JS.contains("cpf10DistributionFieldTierLine")
        && JS.contains("cpf10DistributionVitrinLine")
        && JS.contains("pushCpf10DistributionSettingsLines")
        && JS.contains("dataset.cpf10DistributionFieldR1")
        && EN.contains("shell-settings-distribution-field-summary")
        && TR.contains("shell-settings-distribution-tier-beta-daily")
        && TR.contains("shell-settings-distribution-vitrin-ready")
}

pub fn cpf10_distribution_r1_macos_ui_fixture() -> Option<Cpf10DistributionR1MacosUiFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf10-distribution-r1-macos-ui-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf10_distribution_r1_macos_ui_status() -> Cpf10DistributionR1MacosUiStatus {
    let fixture = cpf10_distribution_r1_macos_ui_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF10_DISTRIBUTION_R1_FIELD_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf10DistributionR1MacosUiFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    Cpf10DistributionR1MacosUiStatus {
        contract,
        settings_field_tier_honest_ui_ready: ready(|f| f.settings_field_tier_honest_ui)
            && settings_field_tier_honest_ui_ready(),
    }
}

pub fn cpf10_distribution_r1_field_ready() -> bool {
    let st = cpf10_distribution_r1_macos_ui_status();
    cpf10_distribution_r1_macos_ui_fixture()
        .is_some_and(|f| f.contract == CPF10_DISTRIBUTION_R1_FIELD_CONTRACT)
        && st.settings_field_tier_honest_ui_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf10_distribution_r1_fixture_parses() {
        let f = cpf10_distribution_r1_macos_ui_fixture().expect("fixture");
        assert_eq!(f.contract, CPF10_DISTRIBUTION_R1_FIELD_CONTRACT);
    }

    #[test]
    fn cpf10_distribution_r1_field_gate() {
        assert!(cpf10_distribution_r1_field_ready());
    }
}