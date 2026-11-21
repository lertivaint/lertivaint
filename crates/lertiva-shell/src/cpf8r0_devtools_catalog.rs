//! CPF-8R-0 — DevTools inspect fixture kataloğu + güvenli varsayılanlar.

use lertiva_core::devtools::{
    cpf8_defaults_secure_when_off, cpf8_inspect_fixture, DEFAULT_DEVTOOLS_PORT,
};
use serde::{Deserialize, Serialize};

pub const CPF8R0_DEVTOOLS_CATALOG_CONTRACT: &str = "cpf8r0-catalog-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8R0DevToolsCatalogFixture {
    pub contract: String,
    pub inspect_fixture_catalog: bool,
    pub secure_defaults_floor: bool,
    pub c11_fixture_floor: bool,
    pub settings_engine_surface: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8R0DevToolsCatalogStatus {
    pub contract: String,
    pub inspect_fixture_catalog_ready: bool,
    pub secure_defaults_floor_ready: bool,
    pub c11_fixture_floor_ready: bool,
    pub settings_engine_surface_ready: bool,
    pub default_devtools_port: u16,
    pub inspect_fixture_url: String,
    pub inspect_fixture_selector: String,
}

pub fn cpf8r0_devtools_catalog_fixture() -> Option<Cpf8R0DevToolsCatalogFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf8r0-devtools-catalog-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn inspect_fixture_valid() -> bool {
    cpf8_inspect_fixture().is_some_and(|fx| {
        !fx.url.is_empty() && !fx.selector.is_empty() && !fx.expected_title_substring.is_empty()
    })
}

pub fn cpf8r0_devtools_catalog_status() -> Cpf8R0DevToolsCatalogStatus {
    let fixture = cpf8r0_devtools_catalog_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF8R0_DEVTOOLS_CATALOG_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf8R0DevToolsCatalogFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let inspect = cpf8_inspect_fixture();
    let inspect_valid = inspect_fixture_valid();
    Cpf8R0DevToolsCatalogStatus {
        contract,
        inspect_fixture_catalog_ready: ready(|f| f.inspect_fixture_catalog) && inspect_valid,
        secure_defaults_floor_ready: ready(|f| f.secure_defaults_floor)
            && cpf8_defaults_secure_when_off(),
        c11_fixture_floor_ready: ready(|f| f.c11_fixture_floor) && inspect_valid,
        settings_engine_surface_ready: ready(|f| f.settings_engine_surface),
        default_devtools_port: DEFAULT_DEVTOOLS_PORT,
        inspect_fixture_url: inspect.as_ref().map(|f| f.url.clone()).unwrap_or_default(),
        inspect_fixture_selector: inspect
            .as_ref()
            .map(|f| f.selector.clone())
            .unwrap_or_default(),
    }
}

pub fn cpf8r0_competitor_contract_ready() -> bool {
    let st = cpf8r0_devtools_catalog_status();
    cpf8r0_devtools_catalog_fixture()
        .is_some_and(|f| f.contract == CPF8R0_DEVTOOLS_CATALOG_CONTRACT)
        && st.inspect_fixture_catalog_ready
        && st.secure_defaults_floor_ready
        && st.c11_fixture_floor_ready
        && st.settings_engine_surface_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf8r0_fixture_parses() {
        let f = cpf8r0_devtools_catalog_fixture().expect("fixture");
        assert_eq!(f.contract, CPF8R0_DEVTOOLS_CATALOG_CONTRACT);
    }

    #[test]
    fn cpf8r0_competitor_contract_gate() {
        assert!(cpf8r0_competitor_contract_ready());
    }
}
