//! CPF-7 EX-4 — sideload issue şablonu üretim + operatör rules digest yolu.

use crate::cpf7_extensions_r3_sideload_field::{
    cpf7_extensions_r3_sideload_field_ready, CPF7_EXTENSIONS_R3_SIDELOAD_FIELD_CONTRACT,
};
use crate::cpf7r2_sideload_signature::{
    cpf7r2_sideload_signature_status, CPF7R2_SIDELOAD_ISSUE_TEMPLATE, CPF7R2_SIDELOAD_REPORT_URL,
    CPF7R2_SIDELOAD_SIGNATURE_CONTRACT,
};
use serde::{Deserialize, Serialize};

pub const CPF7_EXTENSIONS_EX4_SIDELOAD_PRODUCTION_CONTRACT: &str =
    "cpf7-extensions-ex4-sideload-production-v1";
pub const CPF7_SIDELOAD_EXTENSION_ID_ENV: &str = "CPF7_SIDELOAD_EXTENSION_ID";
pub const CPF7_SIDELOAD_RULES_SHA256_ENV: &str = "CPF7_SIDELOAD_RULES_SHA256";
pub const CPF7_SIDELOAD_FIELD_RULES_DIGEST_ENV: &str = "CPF7_SIDELOAD_FIELD_RULES_DIGEST";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsEx4SideloadProductionFixture {
    pub contract: String,
    pub sideload_issue_template_release: bool,
    pub r3_field_operator_scripts: bool,
    pub sideload_field_env: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsEx4SideloadProductionStatus {
    pub contract: String,
    pub sideload_issue_template_release_ready: bool,
    pub r3_field_operator_scripts_ready: bool,
    pub sideload_field_env_ready: bool,
    pub sideload_report_url: String,
    pub issue_template: String,
    pub sideload_extension_id_env: String,
    pub sideload_rules_sha256_env: String,
    pub sideload_field_rules_digest_env: String,
    pub competitor_sideload_contract: String,
    pub r3_sideload_field_contract: String,
}

fn sideload_issue_template_release_ready() -> bool {
    const TEMPLATE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.github/ISSUE_TEMPLATE/extensions-sideload-regression.yml"
    ));
    const VERIFY: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf7r2-sideload-signature.mjs"
    ));
    TEMPLATE.contains("extension_id")
        && TEMPLATE.contains("rules_sha256_hex")
        && TEMPLATE.contains("shell_fix_wave")
        && VERIFY.contains(CPF7R2_SIDELOAD_ISSUE_TEMPLATE)
}

fn sideload_field_env_ready() -> bool {
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf7-sideload-field-probe.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf7-sideload-field-smoke.sh"
    ));
    const PLAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF7_EXTENSIONS_FIELD_100_PLAN.md"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF7_EXTENSIONS_100.md"
    ));
    PROBE.contains(CPF7_SIDELOAD_EXTENSION_ID_ENV)
        && PROBE.contains(CPF7_SIDELOAD_RULES_SHA256_ENV)
        && PROBE.contains(CPF7_SIDELOAD_FIELD_RULES_DIGEST_ENV)
        && SMOKE.contains(CPF7_SIDELOAD_EXTENSION_ID_ENV)
        && SMOKE.contains(CPF7_SIDELOAD_RULES_SHA256_ENV)
        && PLAN.contains(CPF7_SIDELOAD_FIELD_RULES_DIGEST_ENV)
        && DOC.contains(CPF7_SIDELOAD_FIELD_RULES_DIGEST_ENV)
}

pub fn cpf7_extensions_ex4_sideload_production_fixture(
) -> Option<Cpf7ExtensionsEx4SideloadProductionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7-extensions-ex4-sideload-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7_extensions_ex4_sideload_production_status() -> Cpf7ExtensionsEx4SideloadProductionStatus
{
    let fixture = cpf7_extensions_ex4_sideload_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7_EXTENSIONS_EX4_SIDELOAD_PRODUCTION_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf7ExtensionsEx4SideloadProductionFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    let _ = cpf7r2_sideload_signature_status();
    Cpf7ExtensionsEx4SideloadProductionStatus {
        contract,
        sideload_issue_template_release_ready: ready(|f| f.sideload_issue_template_release)
            && sideload_issue_template_release_ready(),
        r3_field_operator_scripts_ready: ready(|f| f.r3_field_operator_scripts)
            && cpf7_extensions_r3_sideload_field_ready(),
        sideload_field_env_ready: ready(|f| f.sideload_field_env) && sideload_field_env_ready(),
        sideload_report_url: CPF7R2_SIDELOAD_REPORT_URL.to_string(),
        issue_template: CPF7R2_SIDELOAD_ISSUE_TEMPLATE.to_string(),
        sideload_extension_id_env: CPF7_SIDELOAD_EXTENSION_ID_ENV.to_string(),
        sideload_rules_sha256_env: CPF7_SIDELOAD_RULES_SHA256_ENV.to_string(),
        sideload_field_rules_digest_env: CPF7_SIDELOAD_FIELD_RULES_DIGEST_ENV.to_string(),
        competitor_sideload_contract: CPF7R2_SIDELOAD_SIGNATURE_CONTRACT.to_string(),
        r3_sideload_field_contract: CPF7_EXTENSIONS_R3_SIDELOAD_FIELD_CONTRACT.to_string(),
    }
}

pub fn cpf7_extensions_ex4_sideload_production_ready() -> bool {
    let st = cpf7_extensions_ex4_sideload_production_status();
    cpf7_extensions_ex4_sideload_production_fixture()
        .is_some_and(|f| f.contract == CPF7_EXTENSIONS_EX4_SIDELOAD_PRODUCTION_CONTRACT)
        && st.sideload_issue_template_release_ready
        && st.r3_field_operator_scripts_ready
        && st.sideload_field_env_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7_extensions_ex4_fixture_parses() {
        let f = cpf7_extensions_ex4_sideload_production_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7_EXTENSIONS_EX4_SIDELOAD_PRODUCTION_CONTRACT);
    }

    #[test]
    fn cpf7_extensions_ex4_sideload_production_gate() {
        assert!(cpf7_extensions_ex4_sideload_production_ready());
    }
}
