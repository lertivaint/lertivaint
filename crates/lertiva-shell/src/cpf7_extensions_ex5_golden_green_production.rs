//! CPF-7 EX-5 — referans golden 5/5 üretim doğrulaması + operatör tam matris yolu.

use crate::cpf7_extensions_r4_golden_green_field::{
    cpf7_extensions_r4_golden_green_field_ready, CPF7_EXTENSIONS_R4_GOLDEN_GREEN_FIELD_CONTRACT,
};
use crate::cpf7r3_golden_green::{cpf7r3_golden_green_status, CPF7R3_GOLDEN_GREEN_CONTRACT};
use lertiva_extensions::CPF7_REFERENCE_GOLDEN_COUNT;
use serde::{Deserialize, Serialize};

pub const CPF7_EXTENSIONS_EX5_GOLDEN_GREEN_PRODUCTION_CONTRACT: &str =
    "cpf7-extensions-ex5-golden-green-production-v1";
pub const CPF7_GOLDEN_GREEN_FIELD_FULL_LIMIT_ENV: &str = "CPF7_GOLDEN_GREEN_FIELD_FULL_LIMIT";
pub const CPF7_GOLDEN_GREEN_FIELD_ID_LIMIT_ENV: &str = "CPF7_GOLDEN_GREEN_FIELD_ID_LIMIT";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsEx5GoldenGreenProductionFixture {
    pub contract: String,
    pub golden_five_catalog_release: bool,
    pub r4_field_operator_scripts: bool,
    pub field_full_limit_env: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsEx5GoldenGreenProductionStatus {
    pub contract: String,
    pub golden_five_catalog_release_ready: bool,
    pub r4_field_operator_scripts_ready: bool,
    pub field_full_limit_env_ready: bool,
    pub reference_golden_target: usize,
    pub reference_golden_manifest_count: usize,
    pub golden_green_field_id_limit_env: String,
    pub golden_green_field_full_limit_env: String,
    pub competitor_golden_green_contract: String,
    pub r4_golden_green_field_contract: String,
}

fn golden_five_catalog_release_ready() -> bool {
    const VERIFY: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf7r3-golden-green.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/run-extensions-reference-golden-smoke.sh"
    ));
    VERIFY.contains("cpf7r3-golden-green-v1")
        && SMOKE.contains("cpf7_reference_golden_manifests_on_disk")
}

fn field_full_limit_env_ready() -> bool {
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf7-golden-green-field-probe.mjs"
    ));
    const PLAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF7_EXTENSIONS_FIELD_100_PLAN.md"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF7_EXTENSIONS_100.md"
    ));
    PROBE.contains(CPF7_GOLDEN_GREEN_FIELD_FULL_LIMIT_ENV)
        && PROBE.contains(CPF7_GOLDEN_GREEN_FIELD_ID_LIMIT_ENV)
        && PLAN.contains(CPF7_GOLDEN_GREEN_FIELD_FULL_LIMIT_ENV)
        && DOC.contains(CPF7_GOLDEN_GREEN_FIELD_ID_LIMIT_ENV)
}

pub fn cpf7_extensions_ex5_golden_green_production_fixture(
) -> Option<Cpf7ExtensionsEx5GoldenGreenProductionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7-extensions-ex5-golden-green-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7_extensions_ex5_golden_green_production_status(
) -> Cpf7ExtensionsEx5GoldenGreenProductionStatus {
    let fixture = cpf7_extensions_ex5_golden_green_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7_EXTENSIONS_EX5_GOLDEN_GREEN_PRODUCTION_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf7ExtensionsEx5GoldenGreenProductionFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    let r3 = cpf7r3_golden_green_status();
    let catalog_ok = r3.reference_golden_manifest_count == CPF7_REFERENCE_GOLDEN_COUNT
        && r3.reference_golden_target == CPF7_REFERENCE_GOLDEN_COUNT;
    Cpf7ExtensionsEx5GoldenGreenProductionStatus {
        contract,
        golden_five_catalog_release_ready: ready(|f| f.golden_five_catalog_release)
            && golden_five_catalog_release_ready()
            && catalog_ok,
        r4_field_operator_scripts_ready: ready(|f| f.r4_field_operator_scripts)
            && cpf7_extensions_r4_golden_green_field_ready(),
        field_full_limit_env_ready: ready(|f| f.field_full_limit_env)
            && field_full_limit_env_ready(),
        reference_golden_target: r3.reference_golden_target,
        reference_golden_manifest_count: r3.reference_golden_manifest_count,
        golden_green_field_id_limit_env: CPF7_GOLDEN_GREEN_FIELD_ID_LIMIT_ENV.to_string(),
        golden_green_field_full_limit_env: CPF7_GOLDEN_GREEN_FIELD_FULL_LIMIT_ENV.to_string(),
        competitor_golden_green_contract: CPF7R3_GOLDEN_GREEN_CONTRACT.to_string(),
        r4_golden_green_field_contract: CPF7_EXTENSIONS_R4_GOLDEN_GREEN_FIELD_CONTRACT.to_string(),
    }
}

pub fn cpf7_extensions_ex5_golden_green_production_ready() -> bool {
    let st = cpf7_extensions_ex5_golden_green_production_status();
    cpf7_extensions_ex5_golden_green_production_fixture()
        .is_some_and(|f| f.contract == CPF7_EXTENSIONS_EX5_GOLDEN_GREEN_PRODUCTION_CONTRACT)
        && st.golden_five_catalog_release_ready
        && st.r4_field_operator_scripts_ready
        && st.field_full_limit_env_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7_extensions_ex5_fixture_parses() {
        let f = cpf7_extensions_ex5_golden_green_production_fixture().expect("fixture");
        assert_eq!(
            f.contract,
            CPF7_EXTENSIONS_EX5_GOLDEN_GREEN_PRODUCTION_CONTRACT
        );
    }

    #[test]
    fn cpf7_extensions_ex5_golden_green_production_gate() {
        assert!(cpf7_extensions_ex5_golden_green_production_ready());
    }
}
