//! CPF-8 DT-4 — C11 competitor bundle tam operatör saha yolu.

use crate::cpf8_devtools_r4_c11_field::{
    cpf8_devtools_r4_c11_field_ready, CPF8_DEVTOOLS_R4_C11_FIELD_CONTRACT,
};
use serde::{Deserialize, Serialize};

pub const CPF8_DEVTOOLS_DT4_C11_PRODUCTION_CONTRACT: &str = "cpf8-devtools-dt4-c11-production-v1";
pub const CPF8_C11_FIELD_COMPETITOR_FULL_ENV: &str = "CPF8_C11_FIELD_COMPETITOR_FULL";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsDt4C11ProductionFixture {
    pub contract: String,
    pub c11_competitor_verify_bundle: bool,
    pub r4_field_operator_scripts: bool,
    pub competitor_field_full_env: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsDt4C11ProductionStatus {
    pub contract: String,
    pub c11_competitor_verify_bundle_ready: bool,
    pub r4_field_operator_scripts_ready: bool,
    pub competitor_field_full_env_ready: bool,
    pub c11_field_competitor_full_env: String,
    pub r4_c11_field_contract: String,
}

fn c11_competitor_verify_bundle_ready() -> bool {
    const C11: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-c11-devtools-competitor.mjs"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/DEVTOOLS_COMPETITOR_PARITY.md"
    ));
    C11.contains("verify-b11-devtools-smoke.mjs")
        && C11.contains("verify-product-finish-pf11b-devtools.mjs")
        && DOC.contains("CPF-8")
        && DOC.contains("C11")
}

fn competitor_field_full_env_ready() -> bool {
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-c11-field-probe.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-c11-field-smoke.sh"
    ));
    const PLAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_100.md"
    ));
    PROBE.contains(CPF8_C11_FIELD_COMPETITOR_FULL_ENV)
        && PROBE.contains("c11_competitor_field_full")
        && SMOKE.contains(CPF8_C11_FIELD_COMPETITOR_FULL_ENV)
        && PLAN.contains(CPF8_C11_FIELD_COMPETITOR_FULL_ENV)
        && DOC.contains(CPF8_C11_FIELD_COMPETITOR_FULL_ENV)
}

pub fn cpf8_devtools_dt4_c11_production_fixture() -> Option<Cpf8DevToolsDt4C11ProductionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf8-devtools-dt4-c11-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf8_devtools_dt4_c11_production_status() -> Cpf8DevToolsDt4C11ProductionStatus {
    let fixture = cpf8_devtools_dt4_c11_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF8_DEVTOOLS_DT4_C11_PRODUCTION_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf8DevToolsDt4C11ProductionFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf8DevToolsDt4C11ProductionStatus {
        contract,
        c11_competitor_verify_bundle_ready: ready(|f| f.c11_competitor_verify_bundle)
            && c11_competitor_verify_bundle_ready(),
        r4_field_operator_scripts_ready: ready(|f| f.r4_field_operator_scripts)
            && cpf8_devtools_r4_c11_field_ready(),
        competitor_field_full_env_ready: ready(|f| f.competitor_field_full_env)
            && competitor_field_full_env_ready(),
        c11_field_competitor_full_env: CPF8_C11_FIELD_COMPETITOR_FULL_ENV.to_string(),
        r4_c11_field_contract: CPF8_DEVTOOLS_R4_C11_FIELD_CONTRACT.to_string(),
    }
}

pub fn cpf8_devtools_dt4_c11_production_ready() -> bool {
    let st = cpf8_devtools_dt4_c11_production_status();
    cpf8_devtools_dt4_c11_production_fixture()
        .is_some_and(|f| f.contract == CPF8_DEVTOOLS_DT4_C11_PRODUCTION_CONTRACT)
        && st.c11_competitor_verify_bundle_ready
        && st.r4_field_operator_scripts_ready
        && st.competitor_field_full_env_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf8_devtools_dt4_fixture_parses() {
        let f = cpf8_devtools_dt4_c11_production_fixture().expect("fixture");
        assert_eq!(f.contract, CPF8_DEVTOOLS_DT4_C11_PRODUCTION_CONTRACT);
    }

    #[test]
    fn cpf8_devtools_dt4_c11_production_gate() {
        assert!(cpf8_devtools_dt4_c11_production_ready());
    }
}
