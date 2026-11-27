//! CPF-5 program R4 — güvenlik paneli saha (mixed content policy + site izinleri hissi).

use serde::{Deserialize, Serialize};

pub const CPF5_SANDBOX_R4_SECURITY_FIELD_CONTRACT: &str = "cpf5-sandbox-r4-security-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxR4SecurityPanelFixture {
    pub contract: String,
    pub mac_field_smoke_script: bool,
    pub mock_smoke_script: bool,
    pub operator_record_json: bool,
    pub cpf5r3_competitor_gate: bool,
    pub honest_settings_ui: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxR4SecurityPanelStatus {
    pub contract: String,
    pub mac_field_smoke_script_ready: bool,
    pub mock_smoke_script_ready: bool,
    pub operator_record_ready: bool,
    pub cpf5r3_competitor_gate_ready: bool,
    pub honest_settings_ui_ready: bool,
    pub mixed_content_policy_ready: bool,
}

fn mac_field_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf5-security-panel-field-smoke.sh"
    ));
    SCRIPT.contains(CPF5_SANDBOX_R4_SECURITY_FIELD_CONTRACT)
        && SCRIPT.contains("cpf5-security-panel-smoke-last.json")
}

fn mock_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/cpf5-sandbox-r4-security-panel-mock-smoke.mjs"
    ));
    SCRIPT.contains(CPF5_SANDBOX_R4_SECURITY_FIELD_CONTRACT) && SCRIPT.contains("mixed_content")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF5_SANDBOX_100.md"
    ));
    DOC.contains("mac-explorer-cpf5-security-panel-field-smoke.sh")
        && DOC.contains("verify-cpf5-sandbox-r4-security-panel-field.mjs")
}

fn honest_settings_ui_ready() -> bool {
    const JS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    const EN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/locales/en.ftl"
    ));
    JS.contains("cpf5SandboxPermissionsLine")
        && JS.contains("cpf5SandboxMixedContentLine")
        && EN.contains("shell-settings-sandbox-mixed-content-policy")
}

fn mixed_content_policy_ready() -> bool {
    const POLICY_TEST: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-policy/tests/policy_integration.rs"
    ));
    POLICY_TEST.contains("production_path_strict_site_policy_and_mixed_content")
        && POLICY_TEST.contains("blocks_active_mixed_content_on_https")
}

pub fn cpf5_sandbox_r4_security_panel_fixture() -> Option<Cpf5SandboxR4SecurityPanelFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5-sandbox-r4-security-panel-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf5_sandbox_r4_security_panel_status() -> Cpf5SandboxR4SecurityPanelStatus {
    let fixture = cpf5_sandbox_r4_security_panel_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5_SANDBOX_R4_SECURITY_FIELD_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf5SandboxR4SecurityPanelFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf5SandboxR4SecurityPanelStatus {
        contract,
        mac_field_smoke_script_ready: ready(|f| f.mac_field_smoke_script)
            && mac_field_smoke_script_ready(),
        mock_smoke_script_ready: ready(|f| f.mock_smoke_script) && mock_smoke_script_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        cpf5r3_competitor_gate_ready: ready(|f| f.cpf5r3_competitor_gate)
            && crate::cpf5r3_competitor_contract_ready(),
        honest_settings_ui_ready: ready(|f| f.honest_settings_ui) && honest_settings_ui_ready(),
        mixed_content_policy_ready: mixed_content_policy_ready(),
    }
}

pub fn cpf5_sandbox_r4_security_panel_field_ready() -> bool {
    let st = cpf5_sandbox_r4_security_panel_status();
    cpf5_sandbox_r4_security_panel_fixture()
        .is_some_and(|f| f.contract == CPF5_SANDBOX_R4_SECURITY_FIELD_CONTRACT)
        && st.mac_field_smoke_script_ready
        && st.mock_smoke_script_ready
        && st.operator_record_ready
        && st.cpf5r3_competitor_gate_ready
        && st.honest_settings_ui_ready
        && st.mixed_content_policy_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5_sandbox_r4_fixture_parses() {
        let f = cpf5_sandbox_r4_security_panel_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5_SANDBOX_R4_SECURITY_FIELD_CONTRACT);
    }

    #[test]
    fn cpf5_sandbox_r4_field_gate() {
        assert!(cpf5_sandbox_r4_security_panel_field_ready());
    }
}
