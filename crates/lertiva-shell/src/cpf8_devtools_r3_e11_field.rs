//! CPF-8 program R3 — E11 program tabanı + inspect fixture saha kaydı.

use crate::cpf8_devtools_r2_b11_field::cpf8_devtools_r2_b11_field_ready;
use crate::cpf8r0_devtools_catalog::cpf8r0_competitor_contract_ready;
use serde::{Deserialize, Serialize};

pub const CPF8_DEVTOOLS_R3_E11_FIELD_CONTRACT: &str = "cpf8-devtools-r3-e11-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsR3E11FieldFixture {
    pub contract: String,
    pub mac_field_smoke_script: bool,
    pub field_probe_script: bool,
    pub operator_record_json: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsR3E11FieldStatus {
    pub contract: String,
    pub mac_field_smoke_script_ready: bool,
    pub field_probe_script_ready: bool,
    pub operator_record_ready: bool,
    pub competitor_e11_floor_ready: bool,
    pub field_smoke_script: &'static str,
}

fn mac_field_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-e11-field-smoke.sh"
    ));
    SCRIPT.contains(CPF8_DEVTOOLS_R3_E11_FIELD_CONTRACT)
        && SCRIPT.contains("cpf8-e11-field-last.json")
        && SCRIPT.contains("verify-e11-devtools.mjs")
}

fn field_probe_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-e11-field-probe.mjs"
    ));
    SCRIPT.contains(CPF8_DEVTOOLS_R3_E11_FIELD_CONTRACT) && SCRIPT.contains("inspect_fixture_url")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_100.md"
    ));
    DOC.contains("mac-explorer-cpf8-e11-field-smoke.sh")
        && DOC.contains("verify-cpf8-devtools-r3-e11-field.mjs")
        && DOC.contains("cpf8-e11-field-last.json")
}

pub fn cpf8_devtools_r3_e11_field_fixture() -> Option<Cpf8DevToolsR3E11FieldFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf8-devtools-r3-e11-field-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf8_devtools_r3_e11_field_status() -> Cpf8DevToolsR3E11FieldStatus {
    let fixture = cpf8_devtools_r3_e11_field_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF8_DEVTOOLS_R3_E11_FIELD_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf8DevToolsR3E11FieldFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let competitor_e11_floor_ready =
        cpf8_devtools_r2_b11_field_ready() && cpf8r0_competitor_contract_ready();
    Cpf8DevToolsR3E11FieldStatus {
        contract,
        mac_field_smoke_script_ready: ready(|f| f.mac_field_smoke_script)
            && mac_field_smoke_script_ready(),
        field_probe_script_ready: ready(|f| f.field_probe_script) && field_probe_script_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        competitor_e11_floor_ready,
        field_smoke_script: "verify-e11-devtools.mjs",
    }
}

pub fn cpf8_devtools_r3_e11_field_ready() -> bool {
    let st = cpf8_devtools_r3_e11_field_status();
    cpf8_devtools_r3_e11_field_fixture()
        .is_some_and(|f| f.contract == CPF8_DEVTOOLS_R3_E11_FIELD_CONTRACT)
        && st.mac_field_smoke_script_ready
        && st.field_probe_script_ready
        && st.operator_record_ready
        && st.competitor_e11_floor_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf8_devtools_r3_fixture_parses() {
        let f = cpf8_devtools_r3_e11_field_fixture().expect("fixture");
        assert_eq!(f.contract, CPF8_DEVTOOLS_R3_E11_FIELD_CONTRACT);
    }

    #[test]
    fn cpf8_devtools_r3_e11_field_gate() {
        assert!(cpf8_devtools_r3_e11_field_ready());
    }
}
