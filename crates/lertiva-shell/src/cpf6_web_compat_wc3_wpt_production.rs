//! CPF-6 WC-3 — WPT alt küme üretim CI + operatör tam limit yolu.

use crate::cpf6_web_compat_r3_wpt_field::{
    cpf6_web_compat_r3_wpt_field_ready, CPF6_WEB_COMPAT_R3_WPT_FIELD_CONTRACT,
};
use crate::cpf6r3_wpt_subset::{cpf6r3_wpt_subset_status, CPF6R3_WPT_SUBSET_CONTRACT};
use serde::{Deserialize, Serialize};

pub const CPF6_WEB_COMPAT_WC3_WPT_PRODUCTION_CONTRACT: &str =
    "cpf6-web-compat-wc3-wpt-production-v1";
pub const CPF6_WPT_FIELD_FULL_LIMIT_ENV: &str = "CPF6_WPT_FIELD_FULL_LIMIT";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatWc3WptProductionFixture {
    pub contract: String,
    pub wpt_ci_release_gate: bool,
    pub r3_field_operator_scripts: bool,
    pub field_full_limit_env: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatWc3WptProductionStatus {
    pub contract: String,
    pub wpt_ci_release_gate_ready: bool,
    pub r3_field_operator_scripts_ready: bool,
    pub field_full_limit_env_ready: bool,
    pub wpt_subset_count: usize,
    pub wpt_field_full_limit_env: String,
    pub competitor_wpt_subset_contract: String,
    pub r3_wpt_field_contract: String,
}

fn wpt_ci_release_gate_ready() -> bool {
    const WF: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.github/workflows/web-compat.yml"
    ));
    const VERIFY: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf6-wpt-subset.mjs"
    ));
    WF.contains("wpt-subset-gate")
        && WF.contains("verify-cpf6-wpt-subset.mjs")
        && VERIFY.contains("wpt-subset-gate")
}

fn field_full_limit_env_ready() -> bool {
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf6-wpt-field-probe.mjs"
    ));
    const PLAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF6_WEB_COMPAT_FIELD_100_PLAN.md"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF6_WEB_COMPAT_100.md"
    ));
    PROBE.contains(CPF6_WPT_FIELD_FULL_LIMIT_ENV)
        && PLAN.contains(CPF6_WPT_FIELD_FULL_LIMIT_ENV)
        && DOC.contains(CPF6_WPT_FIELD_FULL_LIMIT_ENV)
}

pub fn cpf6_web_compat_wc3_wpt_production_fixture() -> Option<Cpf6WebCompatWc3WptProductionFixture>
{
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6-web-compat-wc3-wpt-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6_web_compat_wc3_wpt_production_status() -> Cpf6WebCompatWc3WptProductionStatus {
    let fixture = cpf6_web_compat_wc3_wpt_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6_WEB_COMPAT_WC3_WPT_PRODUCTION_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf6WebCompatWc3WptProductionFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    let r3 = cpf6r3_wpt_subset_status();
    Cpf6WebCompatWc3WptProductionStatus {
        contract,
        wpt_ci_release_gate_ready: ready(|f| f.wpt_ci_release_gate) && wpt_ci_release_gate_ready(),
        r3_field_operator_scripts_ready: ready(|f| f.r3_field_operator_scripts)
            && cpf6_web_compat_r3_wpt_field_ready(),
        field_full_limit_env_ready: ready(|f| f.field_full_limit_env)
            && field_full_limit_env_ready(),
        wpt_subset_count: r3.wpt_subset_count,
        wpt_field_full_limit_env: CPF6_WPT_FIELD_FULL_LIMIT_ENV.to_string(),
        competitor_wpt_subset_contract: CPF6R3_WPT_SUBSET_CONTRACT.to_string(),
        r3_wpt_field_contract: CPF6_WEB_COMPAT_R3_WPT_FIELD_CONTRACT.to_string(),
    }
}

pub fn cpf6_web_compat_wc3_wpt_production_ready() -> bool {
    let st = cpf6_web_compat_wc3_wpt_production_status();
    cpf6_web_compat_wc3_wpt_production_fixture()
        .is_some_and(|f| f.contract == CPF6_WEB_COMPAT_WC3_WPT_PRODUCTION_CONTRACT)
        && st.wpt_ci_release_gate_ready
        && st.r3_field_operator_scripts_ready
        && st.field_full_limit_env_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6_web_compat_wc3_fixture_parses() {
        let f = cpf6_web_compat_wc3_wpt_production_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6_WEB_COMPAT_WC3_WPT_PRODUCTION_CONTRACT);
    }

    #[test]
    fn cpf6_web_compat_wc3_wpt_production_gate() {
        assert!(cpf6_web_compat_wc3_wpt_production_ready());
    }
}
