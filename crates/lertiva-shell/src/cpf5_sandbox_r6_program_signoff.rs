//! CPF-5 program R6 — R0–R5 saha + CPF-5R-7 competitor kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF5_SANDBOX_R6_PROGRAM_CONTRACT: &str = "cpf5-sandbox-r6-program-v1";
pub const CPF5_SANDBOX_PROGRAM_FIELD_PHASES: usize = 6;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxR6ProgramFixture {
    pub contract: String,
    pub aggregates_r0_r5_field: bool,
    pub program_verify_bundle: bool,
    pub operator_record_json: bool,
    pub cpf5r7_competitor_signoff: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxR6ProgramStatus {
    pub contract: String,
    pub aggregates_r0_r5_field_ready: bool,
    pub program_verify_bundle_ready: bool,
    pub operator_record_ready: bool,
    pub cpf5r7_competitor_signoff_ready: bool,
    pub field_phase_count: usize,
    pub program_signoff_script_ready: bool,
}

fn program_verify_bundle_ready() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF5_SANDBOX_100.md"
    ));
    for needle in [
        "verify-cpf5-sandbox-r0-baseline.mjs",
        "verify-cpf5-sandbox-r1-macos-ui.mjs",
        "verify-cpf5-sandbox-r2-cef-helper-field.mjs",
        "verify-cpf5-sandbox-r3-site-isolation-field.mjs",
        "verify-cpf5-sandbox-r4-security-panel-field.mjs",
        "verify-cpf5-sandbox-r5-seatbelt-field.mjs",
        "verify-cpf5-sandbox-r6-program-signoff.mjs",
        "verify-cpf5r7-program-signoff.mjs",
    ] {
        if !DOC.contains(needle) {
            return false;
        }
    }
    true
}

fn program_signoff_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf5-sandbox-r6-program-signoff.mjs"
    ));
    SCRIPT.contains(CPF5_SANDBOX_R6_PROGRAM_CONTRACT)
        && SCRIPT.contains("cpf5-sandbox-r6-program-mock-smoke.mjs")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF5_SANDBOX_100.md"
    ));
    DOC.contains("cpf5-sandbox-program-signoff-last.json")
        && DOC.contains("mac-explorer-cpf5-sandbox-program-r6-signoff.sh")
}

fn aggregates_r0_r5_field_ready() -> bool {
    let r0_doc = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf5-sandbox-r0-baseline.mjs"
    ));
    let r1_doc = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf5-sandbox-r1-macos-ui.mjs"
    ));
    r0_doc.contains("cpf5-sandbox-baseline-v1")
        && r1_doc.contains("cpf5SandboxTierLine")
        && crate::cpf5_sandbox_r2_cef_helper::cpf5_sandbox_r2_cef_helper_field_ready()
        && crate::cpf5_sandbox_r3_site_isolation::cpf5_sandbox_r3_site_isolation_field_ready()
        && crate::cpf5_sandbox_r4_security_panel::cpf5_sandbox_r4_security_panel_field_ready()
        && crate::cpf5_sandbox_r5_seatbelt::cpf5_sandbox_r5_seatbelt_field_ready()
}

pub fn cpf5_sandbox_r6_program_fixture() -> Option<Cpf5SandboxR6ProgramFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5-sandbox-r6-program-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf5_sandbox_r6_program_status() -> Cpf5SandboxR6ProgramStatus {
    let fixture = cpf5_sandbox_r6_program_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5_SANDBOX_R6_PROGRAM_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf5SandboxR6ProgramFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf5SandboxR6ProgramStatus {
        contract,
        aggregates_r0_r5_field_ready: ready(|f| f.aggregates_r0_r5_field)
            && aggregates_r0_r5_field_ready(),
        program_verify_bundle_ready: ready(|f| f.program_verify_bundle)
            && program_verify_bundle_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        cpf5r7_competitor_signoff_ready: ready(|f| f.cpf5r7_competitor_signoff)
            && crate::cpf5r7_competitor_contract_ready(),
        field_phase_count: CPF5_SANDBOX_PROGRAM_FIELD_PHASES,
        program_signoff_script_ready: program_signoff_script_ready(),
    }
}

pub fn cpf5_sandbox_r6_program_field_ready() -> bool {
    let st = cpf5_sandbox_r6_program_status();
    cpf5_sandbox_r6_program_fixture()
        .is_some_and(|f| f.contract == CPF5_SANDBOX_R6_PROGRAM_CONTRACT)
        && st.aggregates_r0_r5_field_ready
        && st.program_verify_bundle_ready
        && st.operator_record_ready
        && st.cpf5r7_competitor_signoff_ready
        && st.program_signoff_script_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5_sandbox_r6_fixture_parses() {
        let f = cpf5_sandbox_r6_program_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5_SANDBOX_R6_PROGRAM_CONTRACT);
    }

    #[test]
    fn cpf5_sandbox_r6_program_gate() {
        assert!(cpf5_sandbox_r6_program_field_ready());
    }
}
