//! CPF-8 program R6 — R0–R5 saha + CPF-8R-7 competitor kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF8_DEVTOOLS_R6_PROGRAM_CONTRACT: &str = "cpf8-devtools-r6-program-v1";
pub const CPF8_DEVTOOLS_PROGRAM_FIELD_PHASES: usize = 7;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsR6ProgramFixture {
    pub contract: String,
    pub aggregates_r0_r5_field: bool,
    pub program_verify_bundle: bool,
    pub operator_record_json: bool,
    pub cpf8r7_competitor_signoff: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsR6ProgramStatus {
    pub contract: String,
    pub aggregates_r0_r5_field_ready: bool,
    pub program_verify_bundle_ready: bool,
    pub operator_record_ready: bool,
    pub cpf8r7_competitor_signoff_ready: bool,
    pub field_phase_count: usize,
    pub program_signoff_script_ready: bool,
}

fn program_verify_bundle_ready() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_100.md"
    ));
    for needle in [
        "verify-cpf8-devtools-r0-baseline.mjs",
        "verify-cpf8-devtools-r1-macos-ui.mjs",
        "verify-cpf8-devtools-r2-b11-field.mjs",
        "verify-cpf8-devtools-r3-e11-field.mjs",
        "verify-cpf8-devtools-r4-c11-field.mjs",
        "verify-cpf8-devtools-r5-production-gate-field.mjs",
        "verify-cpf8-devtools-r6-program-signoff.mjs",
        "verify-cpf8r7-program-signoff.mjs",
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
        "/../../scripts/verify-cpf8-devtools-r6-program-signoff.mjs"
    ));
    SCRIPT.contains(CPF8_DEVTOOLS_R6_PROGRAM_CONTRACT)
        && SCRIPT.contains("cpf8-devtools-r6-program-mock-smoke.mjs")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_100.md"
    ));
    DOC.contains("cpf8-devtools-program-signoff-last.json")
        && DOC.contains("mac-explorer-cpf8-devtools-program-r6-signoff.sh")
}

fn aggregates_r0_r5_field_ready() -> bool {
    let r0 = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf8-devtools-r0-baseline.mjs"
    ));
    r0.contains("cpf8-devtools-baseline-v1")
        && crate::cpf8_devtools_r0_baseline::cpf8_devtools_r0_baseline_gate_ready()
        && crate::cpf8_devtools_r1_macos_ui::cpf8_devtools_r1_field_ready()
        && crate::cpf8_devtools_r2_b11_field::cpf8_devtools_r2_b11_field_ready()
        && crate::cpf8_devtools_r3_e11_field::cpf8_devtools_r3_e11_field_ready()
        && crate::cpf8_devtools_r4_c11_field::cpf8_devtools_r4_c11_field_ready()
        && crate::cpf8_devtools_r5_production_gate_field::cpf8_devtools_r5_production_gate_field_ready()
}

pub fn cpf8_devtools_r6_program_fixture() -> Option<Cpf8DevToolsR6ProgramFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf8-devtools-r6-program-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf8_devtools_r6_program_status() -> Cpf8DevToolsR6ProgramStatus {
    let fixture = cpf8_devtools_r6_program_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF8_DEVTOOLS_R6_PROGRAM_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf8DevToolsR6ProgramFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf8DevToolsR6ProgramStatus {
        contract,
        aggregates_r0_r5_field_ready: ready(|f| f.aggregates_r0_r5_field)
            && aggregates_r0_r5_field_ready(),
        program_verify_bundle_ready: ready(|f| f.program_verify_bundle)
            && program_verify_bundle_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        cpf8r7_competitor_signoff_ready: ready(|f| f.cpf8r7_competitor_signoff)
            && crate::cpf8r7_competitor_contract_ready(),
        field_phase_count: CPF8_DEVTOOLS_PROGRAM_FIELD_PHASES,
        program_signoff_script_ready: program_signoff_script_ready(),
    }
}

pub fn cpf8_devtools_r6_program_field_ready() -> bool {
    let st = cpf8_devtools_r6_program_status();
    cpf8_devtools_r6_program_fixture()
        .is_some_and(|f| f.contract == CPF8_DEVTOOLS_R6_PROGRAM_CONTRACT)
        && st.aggregates_r0_r5_field_ready
        && st.program_verify_bundle_ready
        && st.operator_record_ready
        && st.cpf8r7_competitor_signoff_ready
        && st.program_signoff_script_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf8_devtools_r6_fixture_parses() {
        let f = cpf8_devtools_r6_program_fixture().expect("fixture");
        assert_eq!(f.contract, CPF8_DEVTOOLS_R6_PROGRAM_CONTRACT);
    }

    #[test]
    fn cpf8_devtools_r6_program_gate() {
        assert!(cpf8_devtools_r6_program_field_ready());
    }
}
