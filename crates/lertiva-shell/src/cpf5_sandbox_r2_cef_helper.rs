//! CPF-5 program R2 — macOS `.app` CEF subprocess helper saha smoke (ADR-014).

use serde::{Deserialize, Serialize};

pub const CPF5_SANDBOX_R2_CEF_FIELD_CONTRACT: &str = "cpf5-sandbox-r2-cef-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxR2CefHelperFixture {
    pub contract: String,
    pub mac_field_smoke_script: bool,
    pub spawn_probe_script: bool,
    pub operator_record_json: bool,
    #[serde(default)]
    pub release_matrix_arch_tags: Vec<String>,
    #[serde(default)]
    pub release_gate_contract: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxR2CefHelperStatus {
    pub contract: String,
    pub mac_field_smoke_script_ready: bool,
    pub spawn_probe_script_ready: bool,
    pub operator_record_ready: bool,
    pub adr_subprocess_helper_ready: bool,
    pub release_matrix_ready: bool,
    pub release_gate_contract_ready: bool,
}

fn mac_field_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf5-cef-helper-smoke.sh"
    ));
    SCRIPT.contains(CPF5_SANDBOX_R2_CEF_FIELD_CONTRACT)
        && SCRIPT.contains("cpf5-cef-helper-smoke-last.json")
        && SCRIPT.contains("mac-explorer-cpf5-cef-helper-spawn.mjs")
}

fn spawn_probe_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf5-cef-helper-spawn.mjs"
    ));
    SCRIPT.contains("HELPER_PATH") && SCRIPT.contains("timed_out")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF5_SANDBOX_100.md"
    ));
    DOC.contains("mac-explorer-cpf5-cef-helper-smoke.sh")
        && DOC.contains("verify-cpf5-sandbox-r2-cef-helper-field.mjs")
}

fn adr_subprocess_helper_ready() -> bool {
    const ADR: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/adr/014-cef-subprocess-helper.md"
    ));
    ADR.contains("cef_subprocess_helper") && ADR.contains("LERTIVAINT_CEF_SUBPROCESS_PATH")
}

pub fn cpf5_sandbox_r2_cef_helper_fixture() -> Option<Cpf5SandboxR2CefHelperFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5-sandbox-r2-cef-helper-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf5_sandbox_r2_cef_helper_status() -> Cpf5SandboxR2CefHelperStatus {
    let fixture = cpf5_sandbox_r2_cef_helper_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5_SANDBOX_R2_CEF_FIELD_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf5SandboxR2CefHelperFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf5SandboxR2CefHelperStatus {
        contract,
        mac_field_smoke_script_ready: ready(|f| f.mac_field_smoke_script)
            && mac_field_smoke_script_ready(),
        spawn_probe_script_ready: ready(|f| f.spawn_probe_script) && spawn_probe_script_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        adr_subprocess_helper_ready: adr_subprocess_helper_ready(),
        release_matrix_ready: release_matrix_ready(&fixture),
        release_gate_contract_ready: release_gate_contract_ready(&fixture),
    }
}

fn release_matrix_ready(fixture: &Option<Cpf5SandboxR2CefHelperFixture>) -> bool {
    fixture.as_ref().is_some_and(|f| {
        f.release_matrix_arch_tags.contains(&"aarch64".to_string())
            && f.release_matrix_arch_tags.contains(&"x86_64".to_string())
    })
}

fn release_gate_contract_ready(fixture: &Option<Cpf5SandboxR2CefHelperFixture>) -> bool {
    fixture.as_ref().is_some_and(|f| {
        f.release_gate_contract
            == crate::cpf5_sandbox_sf5_cef_helper_release::CPF5_SANDBOX_SF5_CEF_RELEASE_CONTRACT
    })
}

pub fn cpf5_sandbox_r2_cef_helper_field_ready() -> bool {
    let st = cpf5_sandbox_r2_cef_helper_status();
    cpf5_sandbox_r2_cef_helper_fixture()
        .is_some_and(|f| f.contract == CPF5_SANDBOX_R2_CEF_FIELD_CONTRACT)
        && st.mac_field_smoke_script_ready
        && st.spawn_probe_script_ready
        && st.operator_record_ready
        && st.adr_subprocess_helper_ready
        && st.release_matrix_ready
        && st.release_gate_contract_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5_sandbox_r2_fixture_parses() {
        let f = cpf5_sandbox_r2_cef_helper_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5_SANDBOX_R2_CEF_FIELD_CONTRACT);
    }

    #[test]
    fn cpf5_sandbox_r2_field_gate() {
        assert!(cpf5_sandbox_r2_cef_helper_field_ready());
    }
}
