//! CPF-6 WC-4 — golden 50 katalog üretim doğrulaması + operatör tam matris yolu.

use crate::cpf6_web_compat_r4_golden_fifty_field::{
    cpf6_web_compat_r4_golden_fifty_field_ready, CPF6_WEB_COMPAT_R4_GOLDEN_FIFTY_FIELD_CONTRACT,
};
use crate::cpf6r4_golden_fifty::{cpf6r4_golden_fifty_status, CPF6R4_GOLDEN_FIFTY_CONTRACT};
use lertiva_core::web_compat::CPF6_GOLDEN_LIVE_TARGET;
use serde::{Deserialize, Serialize};

pub const CPF6_WEB_COMPAT_WC4_GOLDEN_FIFTY_PRODUCTION_CONTRACT: &str =
    "cpf6-web-compat-wc4-golden-fifty-production-v1";
pub const CPF6_GOLDEN_FIFTY_FIELD_FULL_LIMIT_ENV: &str = "CPF6_GOLDEN_FIFTY_FIELD_FULL_LIMIT";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatWc4GoldenFiftyProductionFixture {
    pub contract: String,
    pub golden_fifty_catalog_release: bool,
    pub r4_field_operator_scripts: bool,
    pub field_full_limit_env: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatWc4GoldenFiftyProductionStatus {
    pub contract: String,
    pub golden_fifty_catalog_release_ready: bool,
    pub r4_field_operator_scripts_ready: bool,
    pub field_full_limit_env_ready: bool,
    pub golden_live_url_count: usize,
    pub golden_live_target: usize,
    pub golden_fifty_field_full_limit_env: String,
    pub competitor_golden_fifty_contract: String,
    pub r4_golden_fifty_field_contract: String,
}

fn golden_fifty_catalog_release_ready() -> bool {
    const VERIFY: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf6r4-golden-fifty.mjs"
    ));
    const SYNC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/sync-cpf6-golden-live-50.mjs"
    ));
    VERIFY.contains("cpf6-golden-live-urls.json")
        && VERIFY.contains("golden_live_target")
        && SYNC.contains("cpf6-golden-live-urls.json")
}

fn field_full_limit_env_ready() -> bool {
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf6-golden-fifty-field-probe.mjs"
    ));
    const PLAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF6_WEB_COMPAT_FIELD_100_PLAN.md"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF6_WEB_COMPAT_100.md"
    ));
    PROBE.contains(CPF6_GOLDEN_FIFTY_FIELD_FULL_LIMIT_ENV)
        && PLAN.contains(CPF6_GOLDEN_FIFTY_FIELD_FULL_LIMIT_ENV)
        && DOC.contains(CPF6_GOLDEN_FIFTY_FIELD_FULL_LIMIT_ENV)
}

pub fn cpf6_web_compat_wc4_golden_fifty_production_fixture(
) -> Option<Cpf6WebCompatWc4GoldenFiftyProductionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6-web-compat-wc4-golden-fifty-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6_web_compat_wc4_golden_fifty_production_status(
) -> Cpf6WebCompatWc4GoldenFiftyProductionStatus {
    let fixture = cpf6_web_compat_wc4_golden_fifty_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6_WEB_COMPAT_WC4_GOLDEN_FIFTY_PRODUCTION_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf6WebCompatWc4GoldenFiftyProductionFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    let r4 = cpf6r4_golden_fifty_status();
    let catalog_ok =
        r4.golden_fifty_catalog_ready && r4.golden_live_url_count == CPF6_GOLDEN_LIVE_TARGET;
    Cpf6WebCompatWc4GoldenFiftyProductionStatus {
        contract,
        golden_fifty_catalog_release_ready: ready(|f| f.golden_fifty_catalog_release)
            && golden_fifty_catalog_release_ready()
            && catalog_ok,
        r4_field_operator_scripts_ready: ready(|f| f.r4_field_operator_scripts)
            && cpf6_web_compat_r4_golden_fifty_field_ready(),
        field_full_limit_env_ready: ready(|f| f.field_full_limit_env)
            && field_full_limit_env_ready(),
        golden_live_url_count: r4.golden_live_url_count,
        golden_live_target: CPF6_GOLDEN_LIVE_TARGET,
        golden_fifty_field_full_limit_env: CPF6_GOLDEN_FIFTY_FIELD_FULL_LIMIT_ENV.to_string(),
        competitor_golden_fifty_contract: CPF6R4_GOLDEN_FIFTY_CONTRACT.to_string(),
        r4_golden_fifty_field_contract: CPF6_WEB_COMPAT_R4_GOLDEN_FIFTY_FIELD_CONTRACT.to_string(),
    }
}

pub fn cpf6_web_compat_wc4_golden_fifty_production_ready() -> bool {
    let st = cpf6_web_compat_wc4_golden_fifty_production_status();
    cpf6_web_compat_wc4_golden_fifty_production_fixture()
        .is_some_and(|f| f.contract == CPF6_WEB_COMPAT_WC4_GOLDEN_FIFTY_PRODUCTION_CONTRACT)
        && st.golden_fifty_catalog_release_ready
        && st.r4_field_operator_scripts_ready
        && st.field_full_limit_env_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6_web_compat_wc4_fixture_parses() {
        let f = cpf6_web_compat_wc4_golden_fifty_production_fixture().expect("fixture");
        assert_eq!(
            f.contract,
            CPF6_WEB_COMPAT_WC4_GOLDEN_FIFTY_PRODUCTION_CONTRACT
        );
    }

    #[test]
    fn cpf6_web_compat_wc4_golden_fifty_production_gate() {
        assert!(cpf6_web_compat_wc4_golden_fifty_production_ready());
    }
}
