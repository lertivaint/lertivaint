//! CPF-7 EX-2 — uzantılar üretim kapısı (ayar + `sync_production_extensions_process_env`).

use serde::{Deserialize, Serialize};

pub const CPF7_EXTENSIONS_EX2_PRODUCTION_CONTRACT: &str = "cpf7-extensions-ex2-production-v1";
pub const CPF7_PRODUCTION_EXTENSIONS_PREF_ENV: &str = "LERTIVAINT_PRODUCTION_EXTENSIONS";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsEx2ProductionFixture {
    pub contract: String,
    pub shell_settings_field: bool,
    pub core_sync_env: bool,
    pub settings_ui_toggle: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsEx2ProductionStatus {
    pub contract: String,
    pub shell_settings_field_ready: bool,
    pub core_sync_env_ready: bool,
    pub settings_ui_toggle_ready: bool,
    pub production_extensions_pref_env: String,
}

fn shell_settings_field_ready() -> bool {
    const RS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/shell_settings.rs"
    ));
    RS.contains("production_extensions_enabled")
        && RS.contains("default_production_extensions_enabled")
}

fn core_sync_env_ready() -> bool {
    const RS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-extensions/src/lib.rs"
    ));
    RS.contains("sync_production_extensions_process_env")
        && RS.contains(CPF7_PRODUCTION_EXTENSIONS_PREF_ENV)
        && RS.contains("production_extensions_preference_enabled")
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
    HTML.contains("settings-production-extensions")
        && MAIN.contains("production_extensions_enabled")
}

pub fn cpf7_extensions_ex2_production_fixture() -> Option<Cpf7ExtensionsEx2ProductionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7-extensions-ex2-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7_extensions_ex2_production_status() -> Cpf7ExtensionsEx2ProductionStatus {
    let fixture = cpf7_extensions_ex2_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7_EXTENSIONS_EX2_PRODUCTION_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf7ExtensionsEx2ProductionFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf7ExtensionsEx2ProductionStatus {
        contract,
        shell_settings_field_ready: ready(|f| f.shell_settings_field)
            && shell_settings_field_ready(),
        core_sync_env_ready: ready(|f| f.core_sync_env) && core_sync_env_ready(),
        settings_ui_toggle_ready: ready(|f| f.settings_ui_toggle) && settings_ui_toggle_ready(),
        production_extensions_pref_env: CPF7_PRODUCTION_EXTENSIONS_PREF_ENV.to_string(),
    }
}

pub fn cpf7_extensions_ex2_production_ready() -> bool {
    let st = cpf7_extensions_ex2_production_status();
    cpf7_extensions_ex2_production_fixture()
        .is_some_and(|f| f.contract == CPF7_EXTENSIONS_EX2_PRODUCTION_CONTRACT)
        && st.shell_settings_field_ready
        && st.core_sync_env_ready
        && st.settings_ui_toggle_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7_extensions_ex2_fixture_parses() {
        let f = cpf7_extensions_ex2_production_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7_EXTENSIONS_EX2_PRODUCTION_CONTRACT);
    }

    #[test]
    fn cpf7_extensions_ex2_production_gate() {
        assert!(cpf7_extensions_ex2_production_ready());
    }
}
