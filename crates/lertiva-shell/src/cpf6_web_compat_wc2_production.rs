//! CPF-6 WC-2 — web uyumluluk üretim kapısı (ayar + `sync_production_web_compat_process_env`).

use serde::{Deserialize, Serialize};

pub const CPF6_WEB_COMPAT_WC2_PRODUCTION_CONTRACT: &str = "cpf6-web-compat-wc2-production-v1";
pub const CPF6_PRODUCTION_WEB_COMPAT_PREF_ENV: &str = "LERTIVAINT_PRODUCTION_WEB_COMPAT";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatWc2ProductionFixture {
    pub contract: String,
    pub shell_settings_field: bool,
    pub core_sync_env: bool,
    pub settings_ui_toggle: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatWc2ProductionStatus {
    pub contract: String,
    pub shell_settings_field_ready: bool,
    pub core_sync_env_ready: bool,
    pub settings_ui_toggle_ready: bool,
    pub production_web_compat_pref_env: String,
}

fn shell_settings_field_ready() -> bool {
    const RS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/shell_settings.rs"
    ));
    RS.contains("production_web_compat_enabled")
        && RS.contains("default_production_web_compat_enabled")
}

fn core_sync_env_ready() -> bool {
    const RS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-core/src/web_compat.rs"
    ));
    RS.contains("sync_production_web_compat_process_env")
        && RS.contains(CPF6_PRODUCTION_WEB_COMPAT_PREF_ENV)
        && RS.contains("production_web_compat_preference_enabled")
}

fn settings_ui_toggle_ready() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    const MAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/main.js"
    ));
    HTML.contains("settings-production-web-compat")
        && MAIN.contains("production_web_compat_enabled")
}

pub fn cpf6_web_compat_wc2_production_fixture() -> Option<Cpf6WebCompatWc2ProductionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6-web-compat-wc2-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6_web_compat_wc2_production_status() -> Cpf6WebCompatWc2ProductionStatus {
    let fixture = cpf6_web_compat_wc2_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6_WEB_COMPAT_WC2_PRODUCTION_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf6WebCompatWc2ProductionFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf6WebCompatWc2ProductionStatus {
        contract,
        shell_settings_field_ready: ready(|f| f.shell_settings_field)
            && shell_settings_field_ready(),
        core_sync_env_ready: ready(|f| f.core_sync_env) && core_sync_env_ready(),
        settings_ui_toggle_ready: ready(|f| f.settings_ui_toggle) && settings_ui_toggle_ready(),
        production_web_compat_pref_env: CPF6_PRODUCTION_WEB_COMPAT_PREF_ENV.to_string(),
    }
}

pub fn cpf6_web_compat_wc2_production_ready() -> bool {
    let st = cpf6_web_compat_wc2_production_status();
    cpf6_web_compat_wc2_production_fixture()
        .is_some_and(|f| f.contract == CPF6_WEB_COMPAT_WC2_PRODUCTION_CONTRACT)
        && st.shell_settings_field_ready
        && st.core_sync_env_ready
        && st.settings_ui_toggle_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6_web_compat_wc2_fixture_parses() {
        let f = cpf6_web_compat_wc2_production_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6_WEB_COMPAT_WC2_PRODUCTION_CONTRACT);
    }

    #[test]
    fn cpf6_web_compat_wc2_production_gate() {
        assert!(cpf6_web_compat_wc2_production_ready());
    }
}
