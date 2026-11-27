//! CPF-6 WC-5 — kırılma raporu üretim yüzeyi + operatör regression URL yolu.

use crate::cpf6_web_compat_r5_breakage_field::{
    cpf6_web_compat_r5_breakage_field_ready, CPF6_WEB_COMPAT_R5_BREAKAGE_FIELD_CONTRACT,
};
use crate::cpf6r2_breakage_report::{
    cpf6r2_breakage_report_status, CPF6R2_BREAKAGE_ISSUE_TEMPLATE, CPF6R2_BREAKAGE_REPORT_CONTRACT,
    CPF6R2_BREAKAGE_REPORT_URL,
};
use serde::{Deserialize, Serialize};

pub const CPF6_WEB_COMPAT_WC5_BREAKAGE_PRODUCTION_CONTRACT: &str =
    "cpf6-web-compat-wc5-breakage-production-v1";
pub const CPF6_BREAKAGE_REGRESSION_URL_ENV: &str = "CPF6_BREAKAGE_REGRESSION_URL";
pub const CPF6_BREAKAGE_FIXTURE_ID_ENV: &str = "CPF6_BREAKAGE_FIXTURE_ID";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatWc5BreakageProductionFixture {
    pub contract: String,
    pub breakage_issue_template_release: bool,
    pub r5_field_operator_scripts: bool,
    pub regression_url_env: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatWc5BreakageProductionStatus {
    pub contract: String,
    pub breakage_issue_template_release_ready: bool,
    pub r5_field_operator_scripts_ready: bool,
    pub regression_url_env_ready: bool,
    pub breakage_report_url: String,
    pub issue_template: String,
    pub breakage_regression_url_env: String,
    pub breakage_fixture_id_env: String,
    pub competitor_breakage_contract: String,
    pub r5_breakage_field_contract: String,
}

fn breakage_issue_template_release_ready() -> bool {
    const TEMPLATE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.github/ISSUE_TEMPLATE/web-compat-regression.yml"
    ));
    const VERIFY: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf6r2-breakage-report.mjs"
    ));
    TEMPLATE.contains("regression_url")
        && TEMPLATE.contains("fixture_id")
        && TEMPLATE.contains("shell_fix_wave")
        && VERIFY.contains(CPF6R2_BREAKAGE_ISSUE_TEMPLATE)
}

fn regression_url_env_ready() -> bool {
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf6-breakage-field-probe.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf6-breakage-field-smoke.sh"
    ));
    const PLAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF6_WEB_COMPAT_FIELD_100_PLAN.md"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF6_WEB_COMPAT_100.md"
    ));
    PROBE.contains(CPF6_BREAKAGE_REGRESSION_URL_ENV)
        && PROBE.contains(CPF6_BREAKAGE_FIXTURE_ID_ENV)
        && SMOKE.contains(CPF6_BREAKAGE_REGRESSION_URL_ENV)
        && PLAN.contains(CPF6_BREAKAGE_REGRESSION_URL_ENV)
        && DOC.contains(CPF6_BREAKAGE_REGRESSION_URL_ENV)
}

pub fn cpf6_web_compat_wc5_breakage_production_fixture(
) -> Option<Cpf6WebCompatWc5BreakageProductionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6-web-compat-wc5-breakage-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6_web_compat_wc5_breakage_production_status() -> Cpf6WebCompatWc5BreakageProductionStatus
{
    let fixture = cpf6_web_compat_wc5_breakage_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6_WEB_COMPAT_WC5_BREAKAGE_PRODUCTION_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf6WebCompatWc5BreakageProductionFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    let r2 = cpf6r2_breakage_report_status();
    Cpf6WebCompatWc5BreakageProductionStatus {
        contract,
        breakage_issue_template_release_ready: ready(|f| f.breakage_issue_template_release)
            && breakage_issue_template_release_ready()
            && r2.github_issue_template_ready,
        r5_field_operator_scripts_ready: ready(|f| f.r5_field_operator_scripts)
            && cpf6_web_compat_r5_breakage_field_ready(),
        regression_url_env_ready: ready(|f| f.regression_url_env) && regression_url_env_ready(),
        breakage_report_url: CPF6R2_BREAKAGE_REPORT_URL.to_string(),
        issue_template: CPF6R2_BREAKAGE_ISSUE_TEMPLATE.to_string(),
        breakage_regression_url_env: CPF6_BREAKAGE_REGRESSION_URL_ENV.to_string(),
        breakage_fixture_id_env: CPF6_BREAKAGE_FIXTURE_ID_ENV.to_string(),
        competitor_breakage_contract: CPF6R2_BREAKAGE_REPORT_CONTRACT.to_string(),
        r5_breakage_field_contract: CPF6_WEB_COMPAT_R5_BREAKAGE_FIELD_CONTRACT.to_string(),
    }
}

pub fn cpf6_web_compat_wc5_breakage_production_ready() -> bool {
    let st = cpf6_web_compat_wc5_breakage_production_status();
    cpf6_web_compat_wc5_breakage_production_fixture()
        .is_some_and(|f| f.contract == CPF6_WEB_COMPAT_WC5_BREAKAGE_PRODUCTION_CONTRACT)
        && st.breakage_issue_template_release_ready
        && st.r5_field_operator_scripts_ready
        && st.regression_url_env_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6_web_compat_wc5_fixture_parses() {
        let f = cpf6_web_compat_wc5_breakage_production_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6_WEB_COMPAT_WC5_BREAKAGE_PRODUCTION_CONTRACT);
    }

    #[test]
    fn cpf6_web_compat_wc5_breakage_production_gate() {
        assert!(cpf6_web_compat_wc5_breakage_production_ready());
    }
}
