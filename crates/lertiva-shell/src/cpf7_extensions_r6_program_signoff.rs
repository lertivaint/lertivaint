//! CPF-7 program R6 — R0–R4 saha + CPF-7R-7 competitor kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF7_EXTENSIONS_R6_PROGRAM_CONTRACT: &str = "cpf7-extensions-r6-program-v1";
pub const CPF7_EXTENSIONS_PROGRAM_FIELD_PHASES: usize = 6;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsR6ProgramFixture {
    pub contract: String,
    pub aggregates_r0_r4_field: bool,
    pub program_verify_bundle: bool,
    pub operator_record_json: bool,
    pub cpf7r7_competitor_signoff: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsR6ProgramStatus {
    pub contract: String,
    pub aggregates_r0_r4_field_ready: bool,
    pub program_verify_bundle_ready: bool,
    pub operator_record_ready: bool,
    pub cpf7r7_competitor_signoff_ready: bool,
    pub field_phase_count: usize,
    pub program_signoff_script_ready: bool,
}

fn program_verify_bundle_ready() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF7_EXTENSIONS_100.md"
    ));
    for needle in [
        "verify-cpf7-extensions-r0-baseline.mjs",
        "verify-cpf7-extensions-r1-macos-ui.mjs",
        "verify-cpf7-extensions-r2-runtime-host-field.mjs",
        "verify-cpf7-extensions-r3-sideload-field.mjs",
        "verify-cpf7-extensions-r4-golden-green-field.mjs",
        "verify-cpf7-extensions-r6-program-signoff.mjs",
        "verify-cpf7r7-program-signoff.mjs",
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
        "/../../scripts/verify-cpf7-extensions-r6-program-signoff.mjs"
    ));
    SCRIPT.contains(CPF7_EXTENSIONS_R6_PROGRAM_CONTRACT)
        && SCRIPT.contains("cpf7-extensions-r6-program-mock-smoke.mjs")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF7_EXTENSIONS_100.md"
    ));
    DOC.contains("cpf7-extensions-program-signoff-last.json")
        && DOC.contains("mac-explorer-cpf7-extensions-program-r6-signoff.sh")
}

fn aggregates_r0_r4_field_ready() -> bool {
    let r0 = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf7-extensions-r0-baseline.mjs"
    ));
    r0.contains("cpf7-extensions-baseline-v1")
        && crate::cpf7_extensions_r1_macos_ui::cpf7_extensions_r1_field_ready()
        && crate::cpf7_extensions_r2_runtime_host_field::cpf7_extensions_r2_runtime_host_field_ready(
        )
        && crate::cpf7_extensions_r3_sideload_field::cpf7_extensions_r3_sideload_field_ready()
        && crate::cpf7_extensions_r4_golden_green_field::cpf7_extensions_r4_golden_green_field_ready(
        )
        && crate::cpf7_extensions_r0_baseline::cpf7_extensions_r0_baseline_gate_ready()
}

pub fn cpf7_extensions_r6_program_fixture() -> Option<Cpf7ExtensionsR6ProgramFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7-extensions-r6-program-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7_extensions_r6_program_status() -> Cpf7ExtensionsR6ProgramStatus {
    let fixture = cpf7_extensions_r6_program_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7_EXTENSIONS_R6_PROGRAM_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf7ExtensionsR6ProgramFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf7ExtensionsR6ProgramStatus {
        contract,
        aggregates_r0_r4_field_ready: ready(|f| f.aggregates_r0_r4_field)
            && aggregates_r0_r4_field_ready(),
        program_verify_bundle_ready: ready(|f| f.program_verify_bundle)
            && program_verify_bundle_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        cpf7r7_competitor_signoff_ready: ready(|f| f.cpf7r7_competitor_signoff)
            && crate::cpf7r7_competitor_contract_ready(),
        field_phase_count: CPF7_EXTENSIONS_PROGRAM_FIELD_PHASES,
        program_signoff_script_ready: program_signoff_script_ready(),
    }
}

pub fn cpf7_extensions_r6_program_field_ready() -> bool {
    let st = cpf7_extensions_r6_program_status();
    cpf7_extensions_r6_program_fixture()
        .is_some_and(|f| f.contract == CPF7_EXTENSIONS_R6_PROGRAM_CONTRACT)
        && st.aggregates_r0_r4_field_ready
        && st.program_verify_bundle_ready
        && st.operator_record_ready
        && st.cpf7r7_competitor_signoff_ready
        && st.program_signoff_script_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7_extensions_r6_fixture_parses() {
        let f = cpf7_extensions_r6_program_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7_EXTENSIONS_R6_PROGRAM_CONTRACT);
    }

    #[test]
    fn cpf7_extensions_r6_program_gate() {
        assert!(cpf7_extensions_r6_program_field_ready());
    }
}
