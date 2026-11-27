//! CPF-5 SF-2 — macOS günlük üretim sandbox (ayar + `sync_production_sandbox_process_env`).

use serde::{Deserialize, Serialize};

pub const CPF5_SANDBOX_SF2_PRODUCTION_CONTRACT: &str = "cpf5-sandbox-sf2-production-v1";
pub const CPF5_PRODUCTION_SANDBOX_PREF_ENV: &str = "LERTIVAINT_PRODUCTION_SANDBOX";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxSf2ProductionFixture {
    pub contract: String,
    pub shell_settings_field: bool,
    pub core_sync_env: bool,
    pub settings_ui_toggle: bool,
    pub embedded_child_defaults: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxSf2ProductionStatus {
    pub contract: String,
    pub shell_settings_field_ready: bool,
    pub core_sync_env_ready: bool,
    pub settings_ui_toggle_ready: bool,
    pub embedded_child_defaults_ready: bool,
    pub production_sandbox_pref_env: String,
}

fn shell_settings_field_ready() -> bool {
    const RS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/shell_settings.rs"
    ));
    RS.contains("production_sandbox_enabled") && RS.contains("default_production_sandbox_enabled")
}

fn core_sync_env_ready() -> bool {
    const RS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-core/src/sandbox.rs"
    ));
    RS.contains("sync_production_sandbox_process_env")
        && RS.contains(CPF5_PRODUCTION_SANDBOX_PREF_ENV)
        && RS.contains("sandbox_enforcement_effective")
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
    HTML.contains("settings-production-sandbox") && MAIN.contains("production_sandbox_enabled")
}

fn embedded_child_defaults_ready() -> bool {
    const ENV: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-bridge/src/renderer_env.rs"
    ));
    ENV.contains("embedded_macos_production_sandbox_child_default")
        && ENV.contains("production_sandbox_preference_enabled")
        && ENV.contains("macos_cef_child_sandbox_enforce")
}

pub fn cpf5_sandbox_sf2_production_fixture() -> Option<Cpf5SandboxSf2ProductionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5-sandbox-sf2-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf5_sandbox_sf2_production_status() -> Cpf5SandboxSf2ProductionStatus {
    let fixture = cpf5_sandbox_sf2_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5_SANDBOX_SF2_PRODUCTION_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf5SandboxSf2ProductionFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf5SandboxSf2ProductionStatus {
        contract,
        shell_settings_field_ready: ready(|f| f.shell_settings_field)
            && shell_settings_field_ready(),
        core_sync_env_ready: ready(|f| f.core_sync_env) && core_sync_env_ready(),
        settings_ui_toggle_ready: ready(|f| f.settings_ui_toggle) && settings_ui_toggle_ready(),
        embedded_child_defaults_ready: ready(|f| f.embedded_child_defaults)
            && embedded_child_defaults_ready(),
        production_sandbox_pref_env: CPF5_PRODUCTION_SANDBOX_PREF_ENV.to_string(),
    }
}

pub fn cpf5_sandbox_sf2_production_ready() -> bool {
    let st = cpf5_sandbox_sf2_production_status();
    cpf5_sandbox_sf2_production_fixture()
        .is_some_and(|f| f.contract == CPF5_SANDBOX_SF2_PRODUCTION_CONTRACT)
        && st.shell_settings_field_ready
        && st.core_sync_env_ready
        && st.settings_ui_toggle_ready
        && st.embedded_child_defaults_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5_sandbox_sf2_fixture_parses() {
        let f = cpf5_sandbox_sf2_production_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5_SANDBOX_SF2_PRODUCTION_CONTRACT);
    }

    #[test]
    fn cpf5_sandbox_sf2_production_gate() {
        assert!(cpf5_sandbox_sf2_production_ready());
    }
}
