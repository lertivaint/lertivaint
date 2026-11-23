//! CPF-9 program R1 — dürüst macOS Ayarlar Sync/PWA metni.

use serde::{Deserialize, Serialize};

pub const CPF9_SYNC_R1_FIELD_CONTRACT: &str = "cpf9-sync-r1-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9SyncR1MacosUiFixture {
    pub contract: String,
    pub settings_field_tier_honest_ui: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9SyncR1MacosUiStatus {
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
    JS.contains("cpf9SyncFieldTierLine")
        && JS.contains("cpf9SyncLocalFirstLine")
        && JS.contains("cpf9SyncPwaLine")
        && JS.contains("pushCpf9SyncSettingsLines")
        && JS.contains("dataset.cpf9SyncFieldR1")
        && EN.contains("shell-settings-sync-field-summary")
        && TR.contains("shell-settings-sync-tier-beta-daily")
        && TR.contains("shell-settings-sync-local-first-on")
}

pub fn cpf9_sync_r1_macos_ui_fixture() -> Option<Cpf9SyncR1MacosUiFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf9-sync-r1-macos-ui-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf9_sync_r1_macos_ui_status() -> Cpf9SyncR1MacosUiStatus {
    let fixture = cpf9_sync_r1_macos_ui_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF9_SYNC_R1_FIELD_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf9SyncR1MacosUiFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    Cpf9SyncR1MacosUiStatus {
        contract,
        settings_field_tier_honest_ui_ready: ready(|f| f.settings_field_tier_honest_ui)
            && settings_field_tier_honest_ui_ready(),
    }
}

pub fn cpf9_sync_r1_field_ready() -> bool {
    let st = cpf9_sync_r1_macos_ui_status();
    cpf9_sync_r1_macos_ui_fixture()
        .is_some_and(|f| f.contract == CPF9_SYNC_R1_FIELD_CONTRACT)
        && st.settings_field_tier_honest_ui_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf9_sync_r1_fixture_parses() {
        let f = cpf9_sync_r1_macos_ui_fixture().expect("fixture");
        assert_eq!(f.contract, CPF9_SYNC_R1_FIELD_CONTRACT);
    }

    #[test]
    fn cpf9_sync_r1_field_gate() {
        assert!(cpf9_sync_r1_field_ready());
    }
}