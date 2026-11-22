//! CPF-8 DT-2 — B11 ürün smoke üretim CI + operatör tam ürün yolu.

use crate::cpf8_devtools_r2_b11_field::{
    cpf8_devtools_r2_b11_field_ready, CPF8_DEVTOOLS_R2_B11_FIELD_CONTRACT,
};
use serde::{Deserialize, Serialize};

pub const CPF8_DEVTOOLS_DT2_B11_PRODUCTION_CONTRACT: &str = "cpf8-devtools-dt2-b11-production-v1";
pub const CPF8_B11_FIELD_PRODUCT_SMOKE_ENV: &str = "CPF8_B11_FIELD_PRODUCT_SMOKE";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsDt2B11ProductionFixture {
    pub contract: String,
    pub devtools_product_ci_release: bool,
    pub r2_field_operator_scripts: bool,
    pub field_product_smoke_env: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsDt2B11ProductionStatus {
    pub contract: String,
    pub devtools_product_ci_release_ready: bool,
    pub r2_field_operator_scripts_ready: bool,
    pub field_product_smoke_env_ready: bool,
    pub b11_field_product_smoke_env: String,
    pub r2_b11_field_contract: String,
}

fn devtools_product_ci_release_ready() -> bool {
    const WF: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.github/workflows/check.yml"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/run-devtools-product-smoke.sh"
    ));
    WF.contains("devtools-product")
        && WF.contains("run-devtools-product-smoke.sh")
        && SMOKE.contains("verify-b11-devtools-smoke.mjs")
}

fn field_product_smoke_env_ready() -> bool {
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-b11-field-probe.mjs"
    ));
    const PLAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_100.md"
    ));
    PROBE.contains(CPF8_B11_FIELD_PRODUCT_SMOKE_ENV)
        && PLAN.contains(CPF8_B11_FIELD_PRODUCT_SMOKE_ENV)
        && DOC.contains(CPF8_B11_FIELD_PRODUCT_SMOKE_ENV)
}

pub fn cpf8_devtools_dt2_b11_production_fixture() -> Option<Cpf8DevToolsDt2B11ProductionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf8-devtools-dt2-b11-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf8_devtools_dt2_b11_production_status() -> Cpf8DevToolsDt2B11ProductionStatus {
    let fixture = cpf8_devtools_dt2_b11_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF8_DEVTOOLS_DT2_B11_PRODUCTION_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf8DevToolsDt2B11ProductionFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf8DevToolsDt2B11ProductionStatus {
        contract,
        devtools_product_ci_release_ready: ready(|f| f.devtools_product_ci_release)
            && devtools_product_ci_release_ready(),
        r2_field_operator_scripts_ready: ready(|f| f.r2_field_operator_scripts)
            && cpf8_devtools_r2_b11_field_ready(),
        field_product_smoke_env_ready: ready(|f| f.field_product_smoke_env)
            && field_product_smoke_env_ready(),
        b11_field_product_smoke_env: CPF8_B11_FIELD_PRODUCT_SMOKE_ENV.to_string(),
        r2_b11_field_contract: CPF8_DEVTOOLS_R2_B11_FIELD_CONTRACT.to_string(),
    }
}

pub fn cpf8_devtools_dt2_b11_production_ready() -> bool {
    let st = cpf8_devtools_dt2_b11_production_status();
    cpf8_devtools_dt2_b11_production_fixture()
        .is_some_and(|f| f.contract == CPF8_DEVTOOLS_DT2_B11_PRODUCTION_CONTRACT)
        && st.devtools_product_ci_release_ready
        && st.r2_field_operator_scripts_ready
        && st.field_product_smoke_env_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf8_devtools_dt2_fixture_parses() {
        let f = cpf8_devtools_dt2_b11_production_fixture().expect("fixture");
        assert_eq!(f.contract, CPF8_DEVTOOLS_DT2_B11_PRODUCTION_CONTRACT);
    }

    #[test]
    fn cpf8_devtools_dt2_b11_production_gate() {
        assert!(cpf8_devtools_dt2_b11_production_ready());
    }
}
