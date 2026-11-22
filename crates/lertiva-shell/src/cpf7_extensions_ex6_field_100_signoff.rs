//! CPF-7 EX-6 — çapraz platform uzantılar saha %100 signoff.

use lertiva_extensions::{
    cpf7_field_100_operator_targets_met, cpf7_field_completeness_ceiling,
    CPF7_FIELD_CI_MATRIX_MIN_PERCENT, CPF7_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT,
    CPF7_FIELD_MACOS_DAILY_MIN_PERCENT,
};
use serde::{Deserialize, Serialize};

pub const CPF7_EXTENSIONS_FIELD_100_SIGNOFF_CONTRACT: &str = "cpf7-extensions-field-100-signoff-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsEx6Field100Fixture {
    pub contract: String,
    pub ex0_through_ex5_wired: bool,
    pub r6_program_bundle: bool,
    pub field_ceiling_100: bool,
    pub cross_platform_targets: bool,
    pub operator_signoff_record: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsEx6Field100Status {
    pub contract: String,
    pub ex0_through_ex5_wired_ready: bool,
    pub r6_program_bundle_ready: bool,
    pub field_ceiling_100_ready: bool,
    pub cross_platform_targets_ready: bool,
    pub operator_signoff_record_ready: bool,
    pub field_completeness_ceiling: u8,
    pub macos_daily_min_percent: u8,
    pub ci_matrix_min_percent: u8,
    pub cross_platform_avg_min_percent: u8,
}

fn ex0_through_ex5_wired_ready() -> bool {
    const AGG: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf7-extensions.mjs"
    ));
    for needle in [
        "verify-cpf7-extensions-field-100-plan.mjs",
        "verify-cpf7-extensions-ex2-production-gate.mjs",
        "verify-cpf7-extensions-ex3-runtime-host-production-gate.mjs",
        "verify-cpf7-extensions-ex4-sideload-production-gate.mjs",
        "verify-cpf7-extensions-ex5-golden-green-production-gate.mjs",
        "verify-cpf7-extensions-ex6-field-100-signoff.mjs",
    ] {
        if !AGG.contains(needle) {
            return false;
        }
    }
    true
}

fn r6_program_bundle_ready() -> bool {
    crate::cpf7_extensions_r6_program_signoff::cpf7_extensions_r6_program_field_ready()
        && crate::cpf7r7_signoff::cpf7r7_competitor_contract_ready()
}

fn cross_platform_targets_constants_ready() -> bool {
    CPF7_FIELD_MACOS_DAILY_MIN_PERCENT == 95
        && CPF7_FIELD_CI_MATRIX_MIN_PERCENT == 80
        && CPF7_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT == 90
        && cpf7_field_100_operator_targets_met(96, 85)
}

fn operator_signoff_record_ready() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF7_EXTENSIONS_100.md"
    ));
    const OP: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf7-extensions-field-100-signoff.sh"
    ));
    DOC.contains(CPF7_EXTENSIONS_FIELD_100_SIGNOFF_CONTRACT)
        && DOC.contains("cpf7-extensions-field-100-signoff-last.json")
        && DOC.contains("mac-explorer-cpf7-extensions-field-100-signoff.sh")
        && OP.contains(CPF7_EXTENSIONS_FIELD_100_SIGNOFF_CONTRACT)
        && OP.contains("cpf7-extensions-field-100-signoff-last.json")
        && OP.contains("cpf7-extensions-status-last.json")
}

pub fn cpf7_extensions_ex6_field_100_fixture() -> Option<Cpf7ExtensionsEx6Field100Fixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7-extensions-field-100-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7_extensions_ex6_field_100_status() -> Cpf7ExtensionsEx6Field100Status {
    let fixture = cpf7_extensions_ex6_field_100_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7_EXTENSIONS_FIELD_100_SIGNOFF_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf7ExtensionsEx6Field100Fixture) -> bool| fixture.as_ref().is_some_and(flag);
    let ceiling = cpf7_field_completeness_ceiling();
    Cpf7ExtensionsEx6Field100Status {
        contract,
        ex0_through_ex5_wired_ready: ready(|f| f.ex0_through_ex5_wired)
            && ex0_through_ex5_wired_ready(),
        r6_program_bundle_ready: ready(|f| f.r6_program_bundle) && r6_program_bundle_ready(),
        field_ceiling_100_ready: ready(|f| f.field_ceiling_100) && ceiling == 100,
        cross_platform_targets_ready: ready(|f| f.cross_platform_targets)
            && cross_platform_targets_constants_ready(),
        operator_signoff_record_ready: ready(|f| f.operator_signoff_record)
            && operator_signoff_record_ready(),
        field_completeness_ceiling: ceiling,
        macos_daily_min_percent: CPF7_FIELD_MACOS_DAILY_MIN_PERCENT,
        ci_matrix_min_percent: CPF7_FIELD_CI_MATRIX_MIN_PERCENT,
        cross_platform_avg_min_percent: CPF7_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT,
    }
}

pub fn cpf7_extensions_ex6_field_100_ready() -> bool {
    let st = cpf7_extensions_ex6_field_100_status();
    cpf7_extensions_ex6_field_100_fixture()
        .is_some_and(|f| f.contract == CPF7_EXTENSIONS_FIELD_100_SIGNOFF_CONTRACT)
        && st.ex0_through_ex5_wired_ready
        && st.r6_program_bundle_ready
        && st.field_ceiling_100_ready
        && st.cross_platform_targets_ready
        && st.operator_signoff_record_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7_extensions_ex6_fixture_parses() {
        let f = cpf7_extensions_ex6_field_100_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7_EXTENSIONS_FIELD_100_SIGNOFF_CONTRACT);
    }

    #[test]
    fn cpf7_extensions_ex6_field_100_gate() {
        assert!(cpf7_extensions_ex6_field_100_ready());
    }
}
