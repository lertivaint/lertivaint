//! CPF-5R-1 — macOS CEF helper + seatbelt ürün yüzeyi.

use lertiva_core::macos_seatbelt::macos_seatbelt_renderer_product_ready;
use serde::{Deserialize, Serialize};

pub const CPF5R1_MACOS_SANDBOX_CONTRACT: &str = "cpf5r1-macos-v1";
pub const CEF_SUBPROCESS_ENV: &str = "LERTIVAINT_CEF_SUBPROCESS_PATH";
pub const CEF_SUBPROCESS_BINARY: &str = "cef_subprocess_helper";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5R1MacosSandboxFixture {
    pub contract: String,
    pub cef_subprocess_helper_contract: bool,
    pub macos_seatbelt_profile: bool,
    pub macos_stub_roadmap_surface: bool,
    pub settings_security_row: bool,
    pub settings_field_tier_honest_ui: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5R1MacosSandboxStatus {
    pub contract: String,
    pub cef_subprocess_helper_ready: bool,
    pub macos_seatbelt_profile_ready: bool,
    pub macos_stub_roadmap_ready: bool,
    pub settings_security_row_ready: bool,
    pub settings_field_tier_honest_ui_ready: bool,
    pub cef_subprocess_env: String,
}

fn cef_subprocess_helper_contract_ready() -> bool {
    const ADR: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/adr/014-cef-subprocess-helper.md"
    ));
    ADR.contains(CEF_SUBPROCESS_ENV) && ADR.contains(CEF_SUBPROCESS_BINARY)
}

fn macos_stub_roadmap_surface_ready() -> bool {
    const ROADMAP: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SANDBOX_PLATFORM_ROADMAP.md"
    ));
    ROADMAP.contains("macos-renderer-seatbelt.sb")
        && ROADMAP.contains("LERTIVAINT_MACOS_SEATBELT_RENDERER")
}

pub fn cpf5r1_macos_sandbox_fixture() -> Option<Cpf5R1MacosSandboxFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5r1-macos-sandbox-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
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
    JS.contains("cpf5SandboxTierLine")
        && JS.contains("cpf5SandboxEnforceLine")
        && JS.contains("cpf5SandboxSeatbeltLine")
        && JS.contains("cpf5SandboxHelperLine")
        && JS.contains("dataset.cpf5FieldTier")
        && EN.contains("shell-settings-sandbox-field-summary")
        && TR.contains("shell-settings-sandbox-tier-beta-daily")
}

pub fn cpf5r1_macos_sandbox_status() -> Cpf5R1MacosSandboxStatus {
    let fixture = cpf5r1_macos_sandbox_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5R1_MACOS_SANDBOX_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf5R1MacosSandboxFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf5R1MacosSandboxStatus {
        contract,
        cef_subprocess_helper_ready: ready(|f| f.cef_subprocess_helper_contract)
            && cef_subprocess_helper_contract_ready(),
        macos_seatbelt_profile_ready: ready(|f| f.macos_seatbelt_profile)
            && macos_seatbelt_renderer_product_ready(),
        macos_stub_roadmap_ready: ready(|f| f.macos_stub_roadmap_surface)
            && macos_stub_roadmap_surface_ready(),
        settings_security_row_ready: ready(|f| f.settings_security_row),
        settings_field_tier_honest_ui_ready: ready(|f| f.settings_field_tier_honest_ui)
            && settings_field_tier_honest_ui_ready(),
        cef_subprocess_env: CEF_SUBPROCESS_ENV.to_string(),
    }
}

pub fn cpf5r1_competitor_contract_ready() -> bool {
    let st = cpf5r1_macos_sandbox_status();
    cpf5r1_macos_sandbox_fixture().is_some_and(|f| f.contract == CPF5R1_MACOS_SANDBOX_CONTRACT)
        && st.cef_subprocess_helper_ready
        && st.macos_seatbelt_profile_ready
        && st.macos_stub_roadmap_ready
        && st.settings_security_row_ready
        && st.settings_field_tier_honest_ui_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5r1_fixture_parses() {
        let f = cpf5r1_macos_sandbox_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5R1_MACOS_SANDBOX_CONTRACT);
    }

    #[test]
    fn cpf5r1_competitor_contract_gate() {
        assert!(cpf5r1_competitor_contract_ready());
    }
}
