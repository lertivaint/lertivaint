//! CPF-8 DT-3 — E11 program tabanı + inspect fixture tam operatör yolu.

use crate::cpf8_devtools_r3_e11_field::{
    cpf8_devtools_r3_e11_field_ready, CPF8_DEVTOOLS_R3_E11_FIELD_CONTRACT,
};
use serde::{Deserialize, Serialize};

pub const CPF8_DEVTOOLS_DT3_E11_PRODUCTION_CONTRACT: &str = "cpf8-devtools-dt3-e11-production-v1";
pub const CPF8_E11_FIELD_INSPECT_FULL_ENV: &str = "CPF8_E11_FIELD_INSPECT_FULL";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsDt3E11ProductionFixture {
    pub contract: String,
    pub e11_program_verify_bundle: bool,
    pub r3_field_operator_scripts: bool,
    pub inspect_fixture_field_env: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsDt3E11ProductionStatus {
    pub contract: String,
    pub e11_program_verify_bundle_ready: bool,
    pub r3_field_operator_scripts_ready: bool,
    pub inspect_fixture_field_env_ready: bool,
    pub e11_field_inspect_full_env: String,
    pub r3_e11_field_contract: String,
}

fn e11_program_verify_bundle_ready() -> bool {
    const E11: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-e11-devtools.mjs"
    ));
    const ADR: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/adr/465-e11-devtools.md"
    ));
    const FIXTURE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/devtools/cpf8-inspect-fixture.json"
    ));
    E11.contains("devtools_production_gate")
        && ADR.contains("verify-e11-devtools.mjs")
        && FIXTURE.contains("expected_title_substring")
}

fn inspect_fixture_field_env_ready() -> bool {
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-e11-field-probe.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-e11-field-smoke.sh"
    ));
    const PLAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_100.md"
    ));
    PROBE.contains(CPF8_E11_FIELD_INSPECT_FULL_ENV)
        && PROBE.contains("expected_title_substring")
        && SMOKE.contains(CPF8_E11_FIELD_INSPECT_FULL_ENV)
        && PLAN.contains(CPF8_E11_FIELD_INSPECT_FULL_ENV)
        && DOC.contains(CPF8_E11_FIELD_INSPECT_FULL_ENV)
}

pub fn cpf8_devtools_dt3_e11_production_fixture() -> Option<Cpf8DevToolsDt3E11ProductionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf8-devtools-dt3-e11-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf8_devtools_dt3_e11_production_status() -> Cpf8DevToolsDt3E11ProductionStatus {
    let fixture = cpf8_devtools_dt3_e11_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF8_DEVTOOLS_DT3_E11_PRODUCTION_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf8DevToolsDt3E11ProductionFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf8DevToolsDt3E11ProductionStatus {
        contract,
        e11_program_verify_bundle_ready: ready(|f| f.e11_program_verify_bundle)
            && e11_program_verify_bundle_ready(),
        r3_field_operator_scripts_ready: ready(|f| f.r3_field_operator_scripts)
            && cpf8_devtools_r3_e11_field_ready(),
        inspect_fixture_field_env_ready: ready(|f| f.inspect_fixture_field_env)
            && inspect_fixture_field_env_ready(),
        e11_field_inspect_full_env: CPF8_E11_FIELD_INSPECT_FULL_ENV.to_string(),
        r3_e11_field_contract: CPF8_DEVTOOLS_R3_E11_FIELD_CONTRACT.to_string(),
    }
}

pub fn cpf8_devtools_dt3_e11_production_ready() -> bool {
    let st = cpf8_devtools_dt3_e11_production_status();
    cpf8_devtools_dt3_e11_production_fixture()
        .is_some_and(|f| f.contract == CPF8_DEVTOOLS_DT3_E11_PRODUCTION_CONTRACT)
        && st.e11_program_verify_bundle_ready
        && st.r3_field_operator_scripts_ready
        && st.inspect_fixture_field_env_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf8_devtools_dt3_fixture_parses() {
        let f = cpf8_devtools_dt3_e11_production_fixture().expect("fixture");
        assert_eq!(f.contract, CPF8_DEVTOOLS_DT3_E11_PRODUCTION_CONTRACT);
    }

    #[test]
    fn cpf8_devtools_dt3_e11_production_gate() {
        assert!(cpf8_devtools_dt3_e11_production_ready());
    }
}
