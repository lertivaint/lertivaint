//! CPF-7 program R3 — sideload + rules digest saha (issue şablonu + operatör JSON).

use crate::cpf7r2_sideload_signature::{
    cpf7r2_sideload_signature_status, CPF7R2_SIDELOAD_ISSUE_TEMPLATE, CPF7R2_SIDELOAD_REPORT_URL,
};
use serde::{Deserialize, Serialize};

pub const CPF7_EXTENSIONS_R3_SIDELOAD_FIELD_CONTRACT: &str =
    "cpf7-extensions-r3-sideload-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsR3SideloadFieldFixture {
    pub contract: String,
    pub mac_field_smoke_script: bool,
    pub field_probe_script: bool,
    pub operator_record_json: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsR3SideloadFieldStatus {
    pub contract: String,
    pub mac_field_smoke_script_ready: bool,
    pub field_probe_script_ready: bool,
    pub operator_record_ready: bool,
    pub competitor_sideload_ready: bool,
    pub sideload_report_url: String,
    pub issue_template: String,
}

fn mac_field_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf7-sideload-field-smoke.sh"
    ));
    SCRIPT.contains(CPF7_EXTENSIONS_R3_SIDELOAD_FIELD_CONTRACT)
        && SCRIPT.contains("cpf7-sideload-field-last.json")
        && SCRIPT.contains("extensions-sideload-regression.yml")
}

fn field_probe_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf7-sideload-field-probe.mjs"
    ));
    SCRIPT.contains(CPF7_EXTENSIONS_R3_SIDELOAD_FIELD_CONTRACT)
        && SCRIPT.contains("extension_id")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF7_EXTENSIONS_100.md"
    ));
    DOC.contains("mac-explorer-cpf7-sideload-field-smoke.sh")
        && DOC.contains("verify-cpf7-extensions-r3-sideload-field.mjs")
        && DOC.contains("cpf7-sideload-field-last.json")
}

pub fn cpf7_extensions_r3_sideload_field_fixture() -> Option<Cpf7ExtensionsR3SideloadFieldFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7-extensions-r3-sideload-field-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7_extensions_r3_sideload_field_status() -> Cpf7ExtensionsR3SideloadFieldStatus {
    let fixture = cpf7_extensions_r3_sideload_field_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7_EXTENSIONS_R3_SIDELOAD_FIELD_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf7ExtensionsR3SideloadFieldFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let r2 = cpf7r2_sideload_signature_status();
    let competitor = r2.rules_digest_gate_ready
        && r2.sideload_panel_bindings_ready
        && r2.settings_sideload_surface_ready
        && r2.github_issue_template_ready;
    Cpf7ExtensionsR3SideloadFieldStatus {
        contract,
        mac_field_smoke_script_ready: ready(|f| f.mac_field_smoke_script)
            && mac_field_smoke_script_ready(),
        field_probe_script_ready: ready(|f| f.field_probe_script) && field_probe_script_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        competitor_sideload_ready: competitor,
        sideload_report_url: CPF7R2_SIDELOAD_REPORT_URL.to_string(),
        issue_template: CPF7R2_SIDELOAD_ISSUE_TEMPLATE.to_string(),
    }
}

pub fn cpf7_extensions_r3_sideload_field_ready() -> bool {
    let st = cpf7_extensions_r3_sideload_field_status();
    cpf7_extensions_r3_sideload_field_fixture().is_some_and(|f| {
        f.contract == CPF7_EXTENSIONS_R3_SIDELOAD_FIELD_CONTRACT
    }) && st.mac_field_smoke_script_ready
        && st.field_probe_script_ready
        && st.operator_record_ready
        && st.competitor_sideload_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7_extensions_r3_fixture_parses() {
        let f = cpf7_extensions_r3_sideload_field_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7_EXTENSIONS_R3_SIDELOAD_FIELD_CONTRACT);
    }

    #[test]
    fn cpf7_extensions_r3_sideload_field_gate() {
        assert!(cpf7_extensions_r3_sideload_field_ready());
    }
}