//! CPF-6R-0 — web uyumluluk fixture kataloğu + golden live alt küme.

use lertiva_core::web_compat::{
    distinct_fixture_categories, validate_fixtures, C9_COMPETITOR_FIXTURE_MIN,
    CPF6_GOLDEN_LIVE_TARGET, FIXTURE_MIN_COUNT,
};
use serde::{Deserialize, Serialize};

pub const CPF6R0_WEB_COMPAT_CONTRACT: &str = "cpf6r0-catalog-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6R0WebCompatFixture {
    pub contract: String,
    pub fixture_catalog_min: bool,
    pub c9_fixture_floor: bool,
    pub golden_live_subset: bool,
    pub settings_engine_surface: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6R0WebCompatStatus {
    pub contract: String,
    pub fixture_catalog_ready: bool,
    pub c9_fixture_floor_ready: bool,
    pub golden_live_subset_ready: bool,
    pub settings_engine_surface_ready: bool,
    pub fixture_count: usize,
    pub fixture_category_count: usize,
    pub golden_live_url_count: usize,
    pub fixture_min_count: usize,
    pub golden_live_target: usize,
}

fn golden_live_url_count() -> usize {
    const RAW: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/web-compat/cpf6-golden-live-urls.json"
    ));
    #[derive(Deserialize)]
    struct Golden {
        urls: Vec<String>,
    }
    serde_json::from_str::<Golden>(RAW)
        .map(|g| g.urls.len())
        .unwrap_or(0)
}

pub fn cpf6r0_web_compat_fixture() -> Option<Cpf6R0WebCompatFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6r0-web-compat-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6r0_web_compat_status() -> Cpf6R0WebCompatStatus {
    let fixture = cpf6r0_web_compat_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6R0_WEB_COMPAT_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf6R0WebCompatFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let fixture_count = validate_fixtures().unwrap_or(0);
    let golden_count = golden_live_url_count();
    Cpf6R0WebCompatStatus {
        contract,
        fixture_catalog_ready: ready(|f| f.fixture_catalog_min)
            && fixture_count >= FIXTURE_MIN_COUNT,
        c9_fixture_floor_ready: ready(|f| f.c9_fixture_floor)
            && fixture_count >= C9_COMPETITOR_FIXTURE_MIN,
        golden_live_subset_ready: ready(|f| f.golden_live_subset)
            && golden_count > 0
            && golden_count <= CPF6_GOLDEN_LIVE_TARGET,
        settings_engine_surface_ready: ready(|f| f.settings_engine_surface),
        fixture_count,
        fixture_category_count: distinct_fixture_categories(),
        golden_live_url_count: golden_count,
        fixture_min_count: FIXTURE_MIN_COUNT,
        golden_live_target: CPF6_GOLDEN_LIVE_TARGET,
    }
}

pub fn cpf6r0_competitor_contract_ready() -> bool {
    let st = cpf6r0_web_compat_status();
    cpf6r0_web_compat_fixture().is_some_and(|f| f.contract == CPF6R0_WEB_COMPAT_CONTRACT)
        && st.fixture_catalog_ready
        && st.c9_fixture_floor_ready
        && st.golden_live_subset_ready
        && st.settings_engine_surface_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6r0_fixture_parses() {
        let f = cpf6r0_web_compat_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6R0_WEB_COMPAT_CONTRACT);
    }

    #[test]
    fn cpf6r0_competitor_contract_gate() {
        assert!(cpf6r0_competitor_contract_ready());
    }
}
