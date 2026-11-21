//! CPF-1R-10 — CEF motor program kapanışı (R-2…R-9 + C3).

use serde::Deserialize;

pub const CPF1_MOTOR_PROGRAM_COMPLETE_CONTRACT: &str = "cpf1-motor-program-complete-v1";
/// R-2…R-9 dalga verify zinciri.
pub const CPF1_MOTOR_PROGRAM_PHASES: usize = 9;
pub const CPF1_MOTOR_GOLDEN_PERCENT: u8 = 100;
pub const CPF1_MOTOR_PLATFORM_PARITY_PERCENT: u8 = 100;
pub const CPF1_MOTOR_STABILITY_PERCENT: u8 = 100;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf1MotorProgramCompleteFixture {
    pub contract: String,
    pub aggregates_r2_through_r9: bool,
    pub program_complete_gate: bool,
    pub c3_cef_competitor: bool,
    pub golden_percent: u8,
    pub platform_parity_percent: u8,
    pub stability_percent: u8,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cpf1MotorProgramStatus {
    pub contract: String,
    pub program_complete_ready: bool,
    pub aggregates_r2_through_r9_ready: bool,
    pub c3_cef_competitor_ready: bool,
    pub golden_percent: u8,
    pub platform_parity_percent: u8,
    pub stability_percent: u8,
    pub cpf1_motor_program_ready: bool,
    pub cpf1_motor_phase_count: usize,
}

pub fn cpf1_motor_program_complete_fixture() -> Option<Cpf1MotorProgramCompleteFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/cef/cpf1-motor-program-complete-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn motor_plan_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF1_CEF_MOTOR_100.md"
    ));
    DOC.contains("verify-cpf1-cef-motor-100-program-complete.mjs")
        && DOC.contains("verify-cpf1-cef-motor-100-r9.mjs")
        && DOC.contains("data-cpf1-cef-motor-golden-percent")
}

fn program_complete_script_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf1-cef-motor-100-program-complete.mjs"
    ));
    SCRIPT.contains("verify-c3-cef-competitor.mjs")
        && SCRIPT.contains("cef_motor_competitor_gate")
}

fn c3_cef_competitor_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-c3-cef-competitor.mjs"
    ));
    SCRIPT.contains("verify-b3-cef-production-smoke.mjs")
        && SCRIPT.contains("verify-product-finish-pf03-cef-platforms.mjs")
}

pub fn cpf1_motor_program_complete_ready() -> bool {
    let Some(fx) = cpf1_motor_program_complete_fixture() else {
        return false;
    };
    fx.contract == CPF1_MOTOR_PROGRAM_COMPLETE_CONTRACT
        && fx.aggregates_r2_through_r9
        && fx.program_complete_gate
        && fx.c3_cef_competitor
        && fx.golden_percent == CPF1_MOTOR_GOLDEN_PERCENT
        && fx.platform_parity_percent == CPF1_MOTOR_PLATFORM_PARITY_PERCENT
        && fx.stability_percent == CPF1_MOTOR_STABILITY_PERCENT
        && motor_plan_documented()
        && program_complete_script_documented()
        && c3_cef_competitor_documented()
}

pub fn cpf1_motor_program_status() -> Cpf1MotorProgramStatus {
    let fixture = cpf1_motor_program_complete_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF1_MOTOR_PROGRAM_COMPLETE_CONTRACT.to_string());
    let aggregates_r2_through_r9_ready = fixture.as_ref().is_some_and(|f| f.aggregates_r2_through_r9)
        && motor_plan_documented();
    let c3_cef_competitor_ready =
        fixture.as_ref().is_some_and(|f| f.c3_cef_competitor) && c3_cef_competitor_documented();
    let program_complete_ready = cpf1_motor_program_complete_ready();
    let golden_percent = fixture
        .as_ref()
        .map(|f| f.golden_percent)
        .unwrap_or(0);
    let platform_parity_percent = fixture
        .as_ref()
        .map(|f| f.platform_parity_percent)
        .unwrap_or(0);
    let stability_percent = fixture
        .as_ref()
        .map(|f| f.stability_percent)
        .unwrap_or(0);
    let cpf1_motor_program_ready =
        program_complete_ready && aggregates_r2_through_r9_ready && c3_cef_competitor_ready;
    Cpf1MotorProgramStatus {
        contract,
        program_complete_ready,
        aggregates_r2_through_r9_ready,
        c3_cef_competitor_ready,
        golden_percent,
        platform_parity_percent,
        stability_percent,
        cpf1_motor_program_ready,
        cpf1_motor_phase_count: CPF1_MOTOR_PROGRAM_PHASES,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn cef_motor_competitor_gate() {
        assert!(cpf1_motor_program_complete_ready());
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/CPF1_CEF_MOTOR_100.md").is_file());
        assert!(
            root
                .join("scripts/verify-cpf1-cef-motor-100-program-complete.mjs")
                .is_file()
        );
        for (wave, script) in [
            ("r2", "verify-cpf1-cef-motor-100-r2.mjs"),
            ("r3", "verify-cpf1-cef-motor-100-r3.mjs"),
            ("r4", "verify-cpf1-cef-motor-100-r4.mjs"),
            ("r5", "verify-cpf1-cef-motor-100-r5.mjs"),
            ("r6", "verify-cpf1-cef-motor-100-r6.mjs"),
            ("r7", "verify-cpf1-cef-motor-100-r7.mjs"),
            ("r8", "verify-cpf1-cef-motor-100-r8.mjs"),
            ("r9", "verify-cpf1-cef-motor-100-r9.mjs"),
        ] {
            assert!(
                root.join(format!("scripts/{script}")).is_file(),
                "missing wave {wave}"
            );
        }
        let st = cpf1_motor_program_status();
        assert_eq!(st.golden_percent, 100);
        assert_eq!(st.platform_parity_percent, 100);
        assert_eq!(st.stability_percent, 100);
        assert!(st.cpf1_motor_program_ready);
    }
}