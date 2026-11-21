//! CPF-6R-4 — golden canlı 50 URL kataloğu (`cpf6-golden-live-urls.json`).

use lertiva_core::web_compat::CPF6_GOLDEN_LIVE_TARGET;
use serde::{Deserialize, Serialize};

pub const CPF6R4_GOLDEN_FIFTY_CONTRACT: &str = "cpf6r4-golden-fifty-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6R4GoldenFiftyFixture {
    pub contract: String,
    pub golden_fifty_catalog: bool,
    pub sync_script_surface: bool,
    pub settings_golden_fifty_surface: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6R4GoldenFiftyStatus {
    pub contract: String,
    pub golden_fifty_catalog_ready: bool,
    pub sync_script_surface_ready: bool,
    pub settings_golden_fifty_surface_ready: bool,
    pub golden_live_url_count: usize,
    pub golden_live_target: usize,
}

fn golden_live_urls() -> Vec<String> {
    const RAW: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/web-compat/cpf6-golden-live-urls.json"
    ));
    #[derive(Deserialize)]
    struct Golden {
        urls: Vec<String>,
    }
    serde_json::from_str::<Golden>(RAW)
        .map(|g| g.urls)
        .unwrap_or_default()
}

fn sync_script_surface_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/sync-cpf6-golden-live-50.mjs"
    ));
    SCRIPT.contains("cpf6-golden-live-urls.json") && SCRIPT.contains("fixtures.json")
}

pub fn cpf6r4_golden_fifty_fixture() -> Option<Cpf6R4GoldenFiftyFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6r4-golden-fifty-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6r4_golden_fifty_status() -> Cpf6R4GoldenFiftyStatus {
    let fixture = cpf6r4_golden_fifty_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6R4_GOLDEN_FIFTY_CONTRACT.to_string());
    let count = golden_live_urls().len();
    let ready = |flag: fn(&Cpf6R4GoldenFiftyFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf6R4GoldenFiftyStatus {
        contract,
        golden_fifty_catalog_ready: ready(|f| f.golden_fifty_catalog)
            && count == CPF6_GOLDEN_LIVE_TARGET,
        sync_script_surface_ready: ready(|f| f.sync_script_surface) && sync_script_surface_ready(),
        settings_golden_fifty_surface_ready: ready(|f| f.settings_golden_fifty_surface),
        golden_live_url_count: count,
        golden_live_target: CPF6_GOLDEN_LIVE_TARGET,
    }
}

pub fn cpf6r4_competitor_contract_ready() -> bool {
    let st = cpf6r4_golden_fifty_status();
    cpf6r4_golden_fifty_fixture().is_some_and(|f| f.contract == CPF6R4_GOLDEN_FIFTY_CONTRACT)
        && st.golden_fifty_catalog_ready
        && st.sync_script_surface_ready
        && st.settings_golden_fifty_surface_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6r4_fixture_parses() {
        let f = cpf6r4_golden_fifty_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6R4_GOLDEN_FIFTY_CONTRACT);
    }

    #[test]
    fn cpf6r4_competitor_contract_gate() {
        assert!(cpf6r4_competitor_contract_ready());
        assert_eq!(
            cpf6r4_golden_fifty_status().golden_live_url_count,
            CPF6_GOLDEN_LIVE_TARGET
        );
    }
}
