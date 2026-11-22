//! CPF-8 DT-5 — strict üretim kapısı tam operatör saha yolu (R5 ile hizalı).

use crate::cpf8_devtools_r5_production_gate_field::{
    cpf8_devtools_r5_production_gate_field_ready, CPF8_DEVTOOLS_R5_PRODUCTION_GATE_FIELD_CONTRACT,
    CPF8_DEVTOOLS_STRICT_ENV,
};
use serde::{Deserialize, Serialize};

pub const CPF8_DEVTOOLS_DT5_PRODUCTION_GATE_CONTRACT: &str = "cpf8-devtools-dt5-production-gate-v1";
pub const CPF8_PRODUCTION_GATE_FIELD_FULL_ENV: &str = "CPF8_PRODUCTION_GATE_FIELD_FULL";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsDt5ProductionGateFixture {
    pub contract: String,
    pub production_gate_core_release: bool,
    pub r5_field_operator_scripts: bool,
    pub production_gate_field_full_env: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsDt5ProductionGateStatus {
    pub contract: String,
    pub production_gate_core_release_ready: bool,
    pub r5_field_operator_scripts_ready: bool,
    pub production_gate_field_full_env_ready: bool,
    pub production_gate_field_full_env: String,
    pub strict_env_var: String,
    pub r5_production_gate_field_contract: String,
}

fn production_gate_core_release_ready() -> bool {
    const MOCK: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/cpf8-devtools-r5-production-gate-field-mock-smoke.mjs"
    ));
    const CHROME: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    const CORE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-core/src/devtools.rs"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/DEVTOOLS.md"
    ));
    MOCK.contains("cpf8_devtools_r5_")
        && CHROME.contains("cpf8DevToolsProductionGateFieldLine")
        && CORE.contains("evaluate_devtools_production_gate")
        && CORE.contains(CPF8_DEVTOOLS_STRICT_ENV)
        && DOC.contains(CPF8_DEVTOOLS_STRICT_ENV)
}

fn production_gate_field_full_env_ready() -> bool {
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-production-gate-field-probe.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-production-gate-field-smoke.sh"
    ));
    const PLAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_100.md"
    ));
    PROBE.contains(CPF8_PRODUCTION_GATE_FIELD_FULL_ENV)
        && PROBE.contains("production_gate_field_full")
        && SMOKE.contains(CPF8_PRODUCTION_GATE_FIELD_FULL_ENV)
        && PLAN.contains(CPF8_PRODUCTION_GATE_FIELD_FULL_ENV)
        && DOC.contains(CPF8_PRODUCTION_GATE_FIELD_FULL_ENV)
        && PLAN.contains(CPF8_DEVTOOLS_STRICT_ENV)
}

pub fn cpf8_devtools_dt5_production_gate_fixture() -> Option<Cpf8DevToolsDt5ProductionGateFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf8-devtools-dt5-production-gate-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf8_devtools_dt5_production_gate_status() -> Cpf8DevToolsDt5ProductionGateStatus {
    let fixture = cpf8_devtools_dt5_production_gate_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF8_DEVTOOLS_DT5_PRODUCTION_GATE_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf8DevToolsDt5ProductionGateFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    Cpf8DevToolsDt5ProductionGateStatus {
        contract,
        production_gate_core_release_ready: ready(|f| f.production_gate_core_release)
            && production_gate_core_release_ready(),
        r5_field_operator_scripts_ready: ready(|f| f.r5_field_operator_scripts)
            && cpf8_devtools_r5_production_gate_field_ready(),
        production_gate_field_full_env_ready: ready(|f| f.production_gate_field_full_env)
            && production_gate_field_full_env_ready(),
        production_gate_field_full_env: CPF8_PRODUCTION_GATE_FIELD_FULL_ENV.to_string(),
        strict_env_var: CPF8_DEVTOOLS_STRICT_ENV.to_string(),
        r5_production_gate_field_contract: CPF8_DEVTOOLS_R5_PRODUCTION_GATE_FIELD_CONTRACT
            .to_string(),
    }
}

pub fn cpf8_devtools_dt5_production_gate_ready() -> bool {
    let st = cpf8_devtools_dt5_production_gate_status();
    cpf8_devtools_dt5_production_gate_fixture()
        .is_some_and(|f| f.contract == CPF8_DEVTOOLS_DT5_PRODUCTION_GATE_CONTRACT)
        && st.production_gate_core_release_ready
        && st.r5_field_operator_scripts_ready
        && st.production_gate_field_full_env_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf8_devtools_dt5_fixture_parses() {
        let f = cpf8_devtools_dt5_production_gate_fixture().expect("fixture");
        assert_eq!(f.contract, CPF8_DEVTOOLS_DT5_PRODUCTION_GATE_CONTRACT);
    }

    #[test]
    fn cpf8_devtools_dt5_production_gate_gate() {
        assert!(cpf8_devtools_dt5_production_gate_ready());
    }
}
