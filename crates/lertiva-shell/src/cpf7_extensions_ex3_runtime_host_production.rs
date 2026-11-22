//! CPF-7 EX-3 — B10 ürün smoke üretim CI + operatör tam ürün yolu.

use crate::cpf7_extensions_r2_runtime_host_field::{
    cpf7_extensions_r2_runtime_host_field_ready, CPF7_EXTENSIONS_R2_RUNTIME_HOST_FIELD_CONTRACT,
};
use crate::cpf7r1_runtime_host::{cpf7r1_runtime_host_status, CPF7R1_RUNTIME_HOST_CONTRACT};
use serde::{Deserialize, Serialize};

pub const CPF7_EXTENSIONS_EX3_RUNTIME_HOST_PRODUCTION_CONTRACT: &str =
    "cpf7-extensions-ex3-runtime-host-production-v1";
pub const CPF7_RUNTIME_HOST_FIELD_PRODUCT_SMOKE_ENV: &str = "CPF7_RUNTIME_HOST_FIELD_PRODUCT_SMOKE";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsEx3RuntimeHostProductionFixture {
    pub contract: String,
    pub extensions_product_ci_release: bool,
    pub r2_field_operator_scripts: bool,
    pub field_product_smoke_env: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsEx3RuntimeHostProductionStatus {
    pub contract: String,
    pub extensions_product_ci_release_ready: bool,
    pub r2_field_operator_scripts_ready: bool,
    pub field_product_smoke_env_ready: bool,
    pub runtime_host_field_product_smoke_env: String,
    pub competitor_runtime_host_contract: String,
    pub r2_runtime_host_field_contract: String,
}

fn extensions_product_ci_release_ready() -> bool {
    const WF: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.github/workflows/check.yml"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/run-extensions-product-smoke.sh"
    ));
    WF.contains("extensions-product")
        && WF.contains("run-extensions-product-smoke.sh")
        && SMOKE.contains("b10_")
}

fn field_product_smoke_env_ready() -> bool {
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf7-runtime-host-field-probe.mjs"
    ));
    const PLAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF7_EXTENSIONS_FIELD_100_PLAN.md"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF7_EXTENSIONS_100.md"
    ));
    PROBE.contains(CPF7_RUNTIME_HOST_FIELD_PRODUCT_SMOKE_ENV)
        && PLAN.contains(CPF7_RUNTIME_HOST_FIELD_PRODUCT_SMOKE_ENV)
        && DOC.contains(CPF7_RUNTIME_HOST_FIELD_PRODUCT_SMOKE_ENV)
}

pub fn cpf7_extensions_ex3_runtime_host_production_fixture(
) -> Option<Cpf7ExtensionsEx3RuntimeHostProductionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7-extensions-ex3-runtime-host-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7_extensions_ex3_runtime_host_production_status(
) -> Cpf7ExtensionsEx3RuntimeHostProductionStatus {
    let fixture = cpf7_extensions_ex3_runtime_host_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7_EXTENSIONS_EX3_RUNTIME_HOST_PRODUCTION_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf7ExtensionsEx3RuntimeHostProductionFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    let _ = cpf7r1_runtime_host_status();
    Cpf7ExtensionsEx3RuntimeHostProductionStatus {
        contract,
        extensions_product_ci_release_ready: ready(|f| f.extensions_product_ci_release)
            && extensions_product_ci_release_ready(),
        r2_field_operator_scripts_ready: ready(|f| f.r2_field_operator_scripts)
            && cpf7_extensions_r2_runtime_host_field_ready(),
        field_product_smoke_env_ready: ready(|f| f.field_product_smoke_env)
            && field_product_smoke_env_ready(),
        runtime_host_field_product_smoke_env: CPF7_RUNTIME_HOST_FIELD_PRODUCT_SMOKE_ENV.to_string(),
        competitor_runtime_host_contract: CPF7R1_RUNTIME_HOST_CONTRACT.to_string(),
        r2_runtime_host_field_contract: CPF7_EXTENSIONS_R2_RUNTIME_HOST_FIELD_CONTRACT.to_string(),
    }
}

pub fn cpf7_extensions_ex3_runtime_host_production_ready() -> bool {
    let st = cpf7_extensions_ex3_runtime_host_production_status();
    cpf7_extensions_ex3_runtime_host_production_fixture()
        .is_some_and(|f| f.contract == CPF7_EXTENSIONS_EX3_RUNTIME_HOST_PRODUCTION_CONTRACT)
        && st.extensions_product_ci_release_ready
        && st.r2_field_operator_scripts_ready
        && st.field_product_smoke_env_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7_extensions_ex3_fixture_parses() {
        let f = cpf7_extensions_ex3_runtime_host_production_fixture().expect("fixture");
        assert_eq!(
            f.contract,
            CPF7_EXTENSIONS_EX3_RUNTIME_HOST_PRODUCTION_CONTRACT
        );
    }

    #[test]
    fn cpf7_extensions_ex3_runtime_host_production_gate() {
        assert!(cpf7_extensions_ex3_runtime_host_production_ready());
    }
}
