//! CPF-7R-0 — MV3 referans golden kataloğu + MVP API tabanı.

use lertiva_extensions::{
    cpf7_mv3_api_subset_ready, cpf7_reference_golden_ids, CPF7_REFERENCE_GOLDEN_COUNT, MVP_API_IDS,
};
use serde::{Deserialize, Serialize};

pub const CPF7R0_REFERENCE_CATALOG_CONTRACT: &str = "cpf7r0-catalog-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7R0ReferenceCatalogFixture {
    pub contract: String,
    pub reference_golden_five: bool,
    pub mv3_mvp_api_floor: bool,
    pub settings_engine_surface: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7R0ReferenceCatalogStatus {
    pub contract: String,
    pub reference_golden_five_ready: bool,
    pub mv3_mvp_api_floor_ready: bool,
    pub settings_engine_surface_ready: bool,
    pub reference_golden_count: usize,
    pub reference_golden_target: usize,
    pub mvp_api_count: usize,
}

pub fn cpf7r0_reference_catalog_fixture() -> Option<Cpf7R0ReferenceCatalogFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7r0-reference-catalog-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7r0_reference_catalog_status() -> Cpf7R0ReferenceCatalogStatus {
    let fixture = cpf7r0_reference_catalog_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7R0_REFERENCE_CATALOG_CONTRACT.to_string());
    let golden_count = cpf7_reference_golden_ids().len();
    let ready =
        |flag: fn(&Cpf7R0ReferenceCatalogFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf7R0ReferenceCatalogStatus {
        contract,
        reference_golden_five_ready: ready(|f| f.reference_golden_five)
            && golden_count == CPF7_REFERENCE_GOLDEN_COUNT,
        mv3_mvp_api_floor_ready: ready(|f| f.mv3_mvp_api_floor)
            && MVP_API_IDS.len() >= 3
            && cpf7_mv3_api_subset_ready(),
        settings_engine_surface_ready: ready(|f| f.settings_engine_surface),
        reference_golden_count: golden_count,
        reference_golden_target: CPF7_REFERENCE_GOLDEN_COUNT,
        mvp_api_count: MVP_API_IDS.len(),
    }
}

pub fn cpf7r0_competitor_contract_ready() -> bool {
    let st = cpf7r0_reference_catalog_status();
    cpf7r0_reference_catalog_fixture()
        .is_some_and(|f| f.contract == CPF7R0_REFERENCE_CATALOG_CONTRACT)
        && st.reference_golden_five_ready
        && st.mv3_mvp_api_floor_ready
        && st.settings_engine_surface_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7r0_fixture_parses() {
        let f = cpf7r0_reference_catalog_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7R0_REFERENCE_CATALOG_CONTRACT);
    }

    #[test]
    fn cpf7r0_competitor_contract_gate() {
        assert!(cpf7r0_competitor_contract_ready());
    }
}
