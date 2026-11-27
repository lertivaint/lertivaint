//! CPF-8 program R5 — üretim kapısı (strict + UI ack + localhost) saha kaydı.

use crate::cpf8_devtools_r4_c11_field::cpf8_devtools_r4_c11_field_ready;
use serde::{Deserialize, Serialize};

pub const CPF8_DEVTOOLS_R5_PRODUCTION_GATE_FIELD_CONTRACT: &str =
    "cpf8-devtools-r5-production-gate-field-v1";
pub const CPF8_DEVTOOLS_STRICT_ENV: &str = "LERTIVAINT_DEVTOOLS_STRICT";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsR5ProductionGateFieldFixture {
    pub contract: String,
    pub mac_field_smoke_script: bool,
    pub field_probe_script: bool,
    pub operator_record_json: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsR5ProductionGateFieldStatus {
    pub contract: String,
    pub mac_field_smoke_script_ready: bool,
    pub field_probe_script_ready: bool,
    pub operator_record_ready: bool,
    pub competitor_production_gate_ready: bool,
    pub strict_env_var: &'static str,
    pub field_smoke_test: &'static str,
}

fn mac_field_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-production-gate-field-smoke.sh"
    ));
    SCRIPT.contains(CPF8_DEVTOOLS_R5_PRODUCTION_GATE_FIELD_CONTRACT)
        && SCRIPT.contains("cpf8-production-gate-field-last.json")
        && SCRIPT.contains("gate_ready_localhost_opt_in")
}

fn field_probe_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-production-gate-field-probe.mjs"
    ));
    SCRIPT.contains(CPF8_DEVTOOLS_R5_PRODUCTION_GATE_FIELD_CONTRACT)
        && SCRIPT.contains(CPF8_DEVTOOLS_STRICT_ENV)
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_100.md"
    ));
    DOC.contains("mac-explorer-cpf8-production-gate-field-smoke.sh")
        && DOC.contains("verify-cpf8-devtools-r5-production-gate-field.mjs")
        && DOC.contains("cpf8-production-gate-field-last.json")
}

fn competitor_production_gate_ready() -> bool {
    const CORE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-core/src/devtools.rs"
    ));
    const LIB: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/src-tauri/src/lib.rs"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/DEVTOOLS.md"
    ));
    CORE.contains("evaluate_devtools_production_gate")
        && CORE.contains(CPF8_DEVTOOLS_STRICT_ENV)
        && LIB.contains("devtools_production_gate")
        && DOC.contains(CPF8_DEVTOOLS_STRICT_ENV)
}

pub fn cpf8_devtools_r5_production_gate_field_fixture(
) -> Option<Cpf8DevToolsR5ProductionGateFieldFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf8-devtools-r5-production-gate-field-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf8_devtools_r5_production_gate_field_status() -> Cpf8DevToolsR5ProductionGateFieldStatus {
    let fixture = cpf8_devtools_r5_production_gate_field_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF8_DEVTOOLS_R5_PRODUCTION_GATE_FIELD_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf8DevToolsR5ProductionGateFieldFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    let competitor_production_gate_ready =
        cpf8_devtools_r4_c11_field_ready() && competitor_production_gate_ready();
    Cpf8DevToolsR5ProductionGateFieldStatus {
        contract,
        mac_field_smoke_script_ready: ready(|f| f.mac_field_smoke_script)
            && mac_field_smoke_script_ready(),
        field_probe_script_ready: ready(|f| f.field_probe_script) && field_probe_script_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        competitor_production_gate_ready,
        strict_env_var: CPF8_DEVTOOLS_STRICT_ENV,
        field_smoke_test: "gate_ready_localhost_opt_in",
    }
}

pub fn cpf8_devtools_r5_production_gate_field_ready() -> bool {
    let st = cpf8_devtools_r5_production_gate_field_status();
    cpf8_devtools_r5_production_gate_field_fixture()
        .is_some_and(|f| f.contract == CPF8_DEVTOOLS_R5_PRODUCTION_GATE_FIELD_CONTRACT)
        && st.mac_field_smoke_script_ready
        && st.field_probe_script_ready
        && st.operator_record_ready
        && st.competitor_production_gate_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf8_devtools_r5_fixture_parses() {
        let f = cpf8_devtools_r5_production_gate_field_fixture().expect("fixture");
        assert_eq!(f.contract, CPF8_DEVTOOLS_R5_PRODUCTION_GATE_FIELD_CONTRACT);
    }

    #[test]
    fn cpf8_devtools_r5_production_gate_field_gate() {
        assert!(cpf8_devtools_r5_production_gate_field_ready());
    }
}
