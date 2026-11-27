//! CPF-6 program R1 — dürüst macOS Ayarlar web uyumluluk metni.

use serde::{Deserialize, Serialize};

pub const CPF6_WEB_COMPAT_R1_FIELD_CONTRACT: &str = "cpf6-web-compat-r1-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatR1MacosUiFixture {
    pub contract: String,
    pub settings_field_tier_honest_ui: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatR1MacosUiStatus {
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
    JS.contains("cpf6WebCompatTierLine")
        && JS.contains("cpf6WebCompatCatalogLine")
        && JS.contains("cpf6WebCompatGoldenLine")
        && JS.contains("dataset.cpf6WebCompatFieldR1")
        && EN.contains("shell-settings-web-compat-field-summary")
        && TR.contains("shell-settings-web-compat-tier-beta-daily")
}

pub fn cpf6_web_compat_r1_macos_ui_fixture() -> Option<Cpf6WebCompatR1MacosUiFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6-web-compat-r1-macos-ui-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6_web_compat_r1_macos_ui_status() -> Cpf6WebCompatR1MacosUiStatus {
    let fixture = cpf6_web_compat_r1_macos_ui_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6_WEB_COMPAT_R1_FIELD_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf6WebCompatR1MacosUiFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf6WebCompatR1MacosUiStatus {
        contract,
        settings_field_tier_honest_ui_ready: ready(|f| f.settings_field_tier_honest_ui)
            && settings_field_tier_honest_ui_ready(),
    }
}

pub fn cpf6_web_compat_r1_field_ready() -> bool {
    let st = cpf6_web_compat_r1_macos_ui_status();
    cpf6_web_compat_r1_macos_ui_fixture()
        .is_some_and(|f| f.contract == CPF6_WEB_COMPAT_R1_FIELD_CONTRACT)
        && st.settings_field_tier_honest_ui_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6_web_compat_r1_fixture_parses() {
        let f = cpf6_web_compat_r1_macos_ui_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6_WEB_COMPAT_R1_FIELD_CONTRACT);
    }

    #[test]
    fn cpf6_web_compat_r1_field_gate() {
        assert!(cpf6_web_compat_r1_field_ready());
    }
}
