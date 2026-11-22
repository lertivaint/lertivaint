//! CPF-6 program R5 — kırılma raporu saha (issue şablonu + operatör JSON).

use crate::cpf6r2_breakage_report::{
    cpf6r2_breakage_report_status, CPF6R2_BREAKAGE_ISSUE_TEMPLATE, CPF6R2_BREAKAGE_REPORT_URL,
};
use serde::{Deserialize, Serialize};

pub const CPF6_WEB_COMPAT_R5_BREAKAGE_FIELD_CONTRACT: &str = "cpf6-web-compat-r5-breakage-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatR5BreakageFieldFixture {
    pub contract: String,
    pub mac_field_smoke_script: bool,
    pub field_probe_script: bool,
    pub operator_record_json: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatR5BreakageFieldStatus {
    pub contract: String,
    pub mac_field_smoke_script_ready: bool,
    pub field_probe_script_ready: bool,
    pub operator_record_ready: bool,
    pub competitor_breakage_report_ready: bool,
    pub breakage_report_url: String,
    pub issue_template: String,
}

fn mac_field_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf6-breakage-field-smoke.sh"
    ));
    SCRIPT.contains(CPF6_WEB_COMPAT_R5_BREAKAGE_FIELD_CONTRACT)
        && SCRIPT.contains("cpf6-breakage-field-last.json")
        && SCRIPT.contains("web-compat-regression.yml")
}

fn field_probe_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf6-breakage-field-probe.mjs"
    ));
    SCRIPT.contains(CPF6_WEB_COMPAT_R5_BREAKAGE_FIELD_CONTRACT)
        && SCRIPT.contains("regression_url")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF6_WEB_COMPAT_100.md"
    ));
    DOC.contains("mac-explorer-cpf6-breakage-field-smoke.sh")
        && DOC.contains("verify-cpf6-web-compat-r5-breakage-field.mjs")
        && DOC.contains("cpf6-breakage-field-last.json")
}

pub fn cpf6_web_compat_r5_breakage_field_fixture() -> Option<Cpf6WebCompatR5BreakageFieldFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6-web-compat-r5-breakage-field-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6_web_compat_r5_breakage_field_status() -> Cpf6WebCompatR5BreakageFieldStatus {
    let fixture = cpf6_web_compat_r5_breakage_field_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6_WEB_COMPAT_R5_BREAKAGE_FIELD_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf6WebCompatR5BreakageFieldFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let r2 = cpf6r2_breakage_report_status();
    let competitor = r2.github_issue_template_ready
        && r2.breakage_doc_ready
        && r2.settings_report_surface_ready;
    Cpf6WebCompatR5BreakageFieldStatus {
        contract,
        mac_field_smoke_script_ready: ready(|f| f.mac_field_smoke_script)
            && mac_field_smoke_script_ready(),
        field_probe_script_ready: ready(|f| f.field_probe_script) && field_probe_script_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        competitor_breakage_report_ready: competitor,
        breakage_report_url: CPF6R2_BREAKAGE_REPORT_URL.to_string(),
        issue_template: CPF6R2_BREAKAGE_ISSUE_TEMPLATE.to_string(),
    }
}

pub fn cpf6_web_compat_r5_breakage_field_ready() -> bool {
    let st = cpf6_web_compat_r5_breakage_field_status();
    cpf6_web_compat_r5_breakage_field_fixture().is_some_and(|f| {
        f.contract == CPF6_WEB_COMPAT_R5_BREAKAGE_FIELD_CONTRACT
    }) && st.mac_field_smoke_script_ready
        && st.field_probe_script_ready
        && st.operator_record_ready
        && st.competitor_breakage_report_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6_web_compat_r5_fixture_parses() {
        let f = cpf6_web_compat_r5_breakage_field_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6_WEB_COMPAT_R5_BREAKAGE_FIELD_CONTRACT);
    }

    #[test]
    fn cpf6_web_compat_r5_field_gate() {
        assert!(cpf6_web_compat_r5_breakage_field_ready());
    }
}