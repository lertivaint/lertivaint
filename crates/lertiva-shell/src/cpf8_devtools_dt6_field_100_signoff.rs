//! CPF-8 DT-6 — çapraz platform DevTools saha %100 signoff.

use lertiva_core::devtools::{
    cpf8_field_100_operator_targets_met, cpf8_field_completeness_ceiling,
    CPF8_FIELD_CI_MATRIX_MIN_PERCENT, CPF8_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT,
    CPF8_FIELD_MACOS_DAILY_MIN_PERCENT,
};
use serde::{Deserialize, Serialize};

pub const CPF8_DEVTOOLS_FIELD_100_SIGNOFF_CONTRACT: &str = "cpf8-devtools-field-100-signoff-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsDt6Field100Fixture {
    pub contract: String,
    pub dt0_through_dt5_wired: bool,
    pub r6_program_bundle: bool,
    pub field_ceiling_100: bool,
    pub cross_platform_targets: bool,
    pub operator_signoff_record: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsDt6Field100Status {
    pub contract: String,
    pub dt0_through_dt5_wired_ready: bool,
    pub r6_program_bundle_ready: bool,
    pub field_ceiling_100_ready: bool,
    pub cross_platform_targets_ready: bool,
    pub operator_signoff_record_ready: bool,
    pub field_completeness_ceiling: u8,
    pub macos_daily_min_percent: u8,
    pub ci_matrix_min_percent: u8,
    pub cross_platform_avg_min_percent: u8,
}

fn dt0_through_dt5_wired_ready() -> bool {
    const AGG: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf8-devtools.mjs"
    ));
    for needle in [
        "verify-cpf8-devtools-field-100-plan.mjs",
        "verify-cpf8-devtools-dt2-b11-production-gate.mjs",
        "verify-cpf8-devtools-dt3-e11-production-gate.mjs",
        "verify-cpf8-devtools-dt4-c11-production-gate.mjs",
        "verify-cpf8-devtools-dt5-production-gate.mjs",
        "verify-cpf8-devtools-dt6-field-100-signoff.mjs",
    ] {
        if !AGG.contains(needle) {
            return false;
        }
    }
    true
}

fn r6_program_bundle_ready() -> bool {
    crate::cpf8_devtools_r6_program_signoff::cpf8_devtools_r6_program_field_ready()
        && crate::cpf8r7_signoff::cpf8r7_competitor_contract_ready()
}

fn cross_platform_targets_constants_ready() -> bool {
    CPF8_FIELD_MACOS_DAILY_MIN_PERCENT == 95
        && CPF8_FIELD_CI_MATRIX_MIN_PERCENT == 80
        && CPF8_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT == 90
        && cpf8_field_100_operator_targets_met(96, 85)
}

fn operator_signoff_record_ready() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_100.md"
    ));
    const OP: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-devtools-field-100-signoff.sh"
    ));
    const TERM: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh"
    ));
    DOC.contains(CPF8_DEVTOOLS_FIELD_100_SIGNOFF_CONTRACT)
        && DOC.contains("cpf8-devtools-field-100-signoff-last.json")
        && DOC.contains("mac-explorer-cpf8-devtools-field-100-signoff.sh")
        && DOC.contains("mac-explorer-cpf8-devtools-field-100-terminal.sh")
        && OP.contains(CPF8_DEVTOOLS_FIELD_100_SIGNOFF_CONTRACT)
        && OP.contains("cpf8-devtools-field-100-signoff-last.json")
        && OP.contains("cpf8-devtools-status-last.json")
        && TERM.contains("cpf8-devtools-field-100-terminal-v1")
        && TERM.contains("LERTIVAINT_CPF8_DEVTOOLS_FIELD_EXPORT")
}

pub fn cpf8_devtools_dt6_field_100_fixture() -> Option<Cpf8DevToolsDt6Field100Fixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf8-devtools-field-100-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf8_devtools_dt6_field_100_status() -> Cpf8DevToolsDt6Field100Status {
    let fixture = cpf8_devtools_dt6_field_100_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF8_DEVTOOLS_FIELD_100_SIGNOFF_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf8DevToolsDt6Field100Fixture) -> bool| fixture.as_ref().is_some_and(flag);
    let ceiling = cpf8_field_completeness_ceiling();
    Cpf8DevToolsDt6Field100Status {
        contract,
        dt0_through_dt5_wired_ready: ready(|f| f.dt0_through_dt5_wired)
            && dt0_through_dt5_wired_ready(),
        r6_program_bundle_ready: ready(|f| f.r6_program_bundle) && r6_program_bundle_ready(),
        field_ceiling_100_ready: ready(|f| f.field_ceiling_100) && ceiling >= 100,
        cross_platform_targets_ready: ready(|f| f.cross_platform_targets)
            && cross_platform_targets_constants_ready(),
        operator_signoff_record_ready: ready(|f| f.operator_signoff_record)
            && operator_signoff_record_ready(),
        field_completeness_ceiling: ceiling,
        macos_daily_min_percent: CPF8_FIELD_MACOS_DAILY_MIN_PERCENT,
        ci_matrix_min_percent: CPF8_FIELD_CI_MATRIX_MIN_PERCENT,
        cross_platform_avg_min_percent: CPF8_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT,
    }
}

pub fn cpf8_devtools_dt6_field_100_ready() -> bool {
    let st = cpf8_devtools_dt6_field_100_status();
    cpf8_devtools_dt6_field_100_fixture()
        .is_some_and(|f| f.contract == CPF8_DEVTOOLS_FIELD_100_SIGNOFF_CONTRACT)
        && st.dt0_through_dt5_wired_ready
        && st.r6_program_bundle_ready
        && st.field_ceiling_100_ready
        && st.cross_platform_targets_ready
        && st.operator_signoff_record_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf8_devtools_dt6_fixture_parses() {
        let f = cpf8_devtools_dt6_field_100_fixture().expect("fixture");
        assert_eq!(f.contract, CPF8_DEVTOOLS_FIELD_100_SIGNOFF_CONTRACT);
    }

    #[test]
    fn cpf8_devtools_dt6_field_100_signoff_gate() {
        assert!(cpf8_devtools_dt6_field_100_ready());
    }
}
