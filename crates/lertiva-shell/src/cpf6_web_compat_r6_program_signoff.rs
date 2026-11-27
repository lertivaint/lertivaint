//! CPF-6 program R6 — R0–R5 saha + CPF-6R-7 competitor kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF6_WEB_COMPAT_R6_PROGRAM_CONTRACT: &str = "cpf6-web-compat-r6-program-v1";
pub const CPF6_WEB_COMPAT_PROGRAM_FIELD_PHASES: usize = 7;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatR6ProgramFixture {
    pub contract: String,
    pub aggregates_r0_r5_field: bool,
    pub program_verify_bundle: bool,
    pub operator_record_json: bool,
    pub cpf6r7_competitor_signoff: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatR6ProgramStatus {
    pub contract: String,
    pub aggregates_r0_r5_field_ready: bool,
    pub program_verify_bundle_ready: bool,
    pub operator_record_ready: bool,
    pub cpf6r7_competitor_signoff_ready: bool,
    pub field_phase_count: usize,
    pub program_signoff_script_ready: bool,
}

fn program_verify_bundle_ready() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF6_WEB_COMPAT_100.md"
    ));
    for needle in [
        "verify-cpf6-web-compat-r0-baseline.mjs",
        "verify-cpf6-web-compat-r1-macos-ui.mjs",
        "verify-cpf6-web-compat-r2-golden-field.mjs",
        "verify-cpf6-web-compat-r3-wpt-field.mjs",
        "verify-cpf6-web-compat-r4-golden-fifty-field.mjs",
        "verify-cpf6-web-compat-r5-breakage-field.mjs",
        "verify-cpf6-web-compat-r6-program-signoff.mjs",
        "verify-cpf6r7-program-signoff.mjs",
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
        "/../../scripts/verify-cpf6-web-compat-r6-program-signoff.mjs"
    ));
    SCRIPT.contains(CPF6_WEB_COMPAT_R6_PROGRAM_CONTRACT)
        && SCRIPT.contains("cpf6-web-compat-r6-program-mock-smoke.mjs")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF6_WEB_COMPAT_100.md"
    ));
    const INTEL: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf6-intel-field-signoff-smoke.sh"
    ));
    DOC.contains("cpf6-web-compat-program-signoff-last.json")
        && DOC.contains("mac-explorer-cpf6-web-compat-program-r6-signoff.sh")
        && DOC.contains("mac-explorer-cpf6-intel-field-signoff-smoke.sh")
        && DOC.contains("cpf6-intel-field-chain-v1")
        && (INTEL.contains("verify-cpf6-web-compat.mjs")
            || INTEL.contains("verify-cpf6-intel-field-signoff.mjs"))
        && INTEL.contains("mac-explorer-cpf6-web-compat-program-r6-signoff.sh")
}

fn aggregates_r0_r5_field_ready() -> bool {
    let r0 = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf6-web-compat-r0-baseline.mjs"
    ));
    r0.contains("cpf6-web-compat-baseline-v1")
        && crate::cpf6_web_compat_r1_macos_ui::cpf6_web_compat_r1_field_ready()
        && crate::cpf6_web_compat_r2_golden_field::cpf6_web_compat_r2_golden_field_ready()
        && crate::cpf6_web_compat_r3_wpt_field::cpf6_web_compat_r3_wpt_field_ready()
        && crate::cpf6_web_compat_r4_golden_fifty_field::cpf6_web_compat_r4_golden_fifty_field_ready(
        )
        && crate::cpf6_web_compat_r5_breakage_field::cpf6_web_compat_r5_breakage_field_ready()
}

pub fn cpf6_web_compat_r6_program_fixture() -> Option<Cpf6WebCompatR6ProgramFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6-web-compat-r6-program-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6_web_compat_r6_program_status() -> Cpf6WebCompatR6ProgramStatus {
    let fixture = cpf6_web_compat_r6_program_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6_WEB_COMPAT_R6_PROGRAM_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf6WebCompatR6ProgramFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf6WebCompatR6ProgramStatus {
        contract,
        aggregates_r0_r5_field_ready: ready(|f| f.aggregates_r0_r5_field)
            && aggregates_r0_r5_field_ready(),
        program_verify_bundle_ready: ready(|f| f.program_verify_bundle)
            && program_verify_bundle_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        cpf6r7_competitor_signoff_ready: ready(|f| f.cpf6r7_competitor_signoff)
            && crate::cpf6r7_competitor_contract_ready(),
        field_phase_count: CPF6_WEB_COMPAT_PROGRAM_FIELD_PHASES,
        program_signoff_script_ready: program_signoff_script_ready(),
    }
}

pub fn cpf6_web_compat_r6_program_field_ready() -> bool {
    let st = cpf6_web_compat_r6_program_status();
    cpf6_web_compat_r6_program_fixture()
        .is_some_and(|f| f.contract == CPF6_WEB_COMPAT_R6_PROGRAM_CONTRACT)
        && st.aggregates_r0_r5_field_ready
        && st.program_verify_bundle_ready
        && st.operator_record_ready
        && st.cpf6r7_competitor_signoff_ready
        && st.program_signoff_script_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6_web_compat_r6_fixture_parses() {
        let f = cpf6_web_compat_r6_program_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6_WEB_COMPAT_R6_PROGRAM_CONTRACT);
    }

    #[test]
    fn cpf6_web_compat_r6_program_gate() {
        assert!(cpf6_web_compat_r6_program_field_ready());
    }
}
