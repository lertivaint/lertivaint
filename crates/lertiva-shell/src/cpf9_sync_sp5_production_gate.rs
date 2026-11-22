//! CPF-9 SP-5 — `LERTIVAINT_SYNC_PWA_STRICT` üretim kapısı tam operatör saha yolu.

use crate::cpf9_sync_sp4_c13_production::cpf9_sync_sp4_c13_production_ready;
use serde::{Deserialize, Serialize};

pub const CPF9_SYNC_SP5_PRODUCTION_GATE_CONTRACT: &str = "cpf9-sync-sp5-production-gate-v1";
pub const CPF9_SYNC_PWA_STRICT_ENV: &str = "LERTIVAINT_SYNC_PWA_STRICT";
pub const CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL_ENV: &str =
    "CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL";

const CPF9_SYNC_PRODUCTION_GATE_FIELD_CONTRACT: &str = "cpf9-sync-production-gate-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9SyncSp5ProductionGateFixture {
    pub contract: String,
    pub production_gate_mock_smoke: bool,
    pub production_gate_field_operator_scripts: bool,
    pub production_gate_field_full_env: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9SyncSp5ProductionGateStatus {
    pub contract: String,
    pub production_gate_mock_smoke_ready: bool,
    pub production_gate_field_operator_scripts_ready: bool,
    pub production_gate_field_full_env_ready: bool,
    pub sync_pwa_strict_env: String,
    pub production_gate_field_full_env: String,
    pub production_gate_field_contract: String,
}

fn production_gate_mock_smoke_ready() -> bool {
    const MOCK: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/cpf9-sync-sp5-production-gate-field-mock-smoke.mjs"
    ));
    const SYNC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-sync/src/lib.rs"
    ));
    const LIB: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/src-tauri/src/lib.rs"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SYNC_PWA_PRODUCTION.md"
    ));
    MOCK.contains("gate_strict")
        && MOCK.contains("mac-explorer-cpf9-production-gate-field-probe.mjs")
        && SYNC.contains(CPF9_SYNC_PWA_STRICT_ENV)
        && SYNC.contains("evaluate_sync_pwa_production_gate")
        && LIB.contains("sync_pwa_production_gate")
        && DOC.contains(CPF9_SYNC_PWA_STRICT_ENV)
        && cpf9_sync_sp4_c13_production_ready()
}

fn production_gate_field_operator_scripts_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-production-gate-field-smoke.sh"
    ));
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-production-gate-field-probe.mjs"
    ));
    SCRIPT.contains(CPF9_SYNC_PRODUCTION_GATE_FIELD_CONTRACT)
        && SCRIPT.contains("cpf9-production-gate-field-last.json")
        && SCRIPT.contains(CPF9_SYNC_PWA_STRICT_ENV)
        && PROBE.contains(CPF9_SYNC_PRODUCTION_GATE_FIELD_CONTRACT)
        && PROBE.contains("production_gate_field_full")
}

fn production_gate_field_full_env_ready() -> bool {
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-production-gate-field-probe.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-production-gate-field-smoke.sh"
    ));
    const PLAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF9_SYNC_FIELD_100_PLAN.md"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF9_SYNC_100.md"
    ));
    PROBE.contains(CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL_ENV)
        && SMOKE.contains(CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL_ENV)
        && PLAN.contains(CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL_ENV)
        && PLAN.contains(CPF9_SYNC_PWA_STRICT_ENV)
        && DOC.contains(CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL_ENV)
        && DOC.contains(CPF9_SYNC_PWA_STRICT_ENV)
}

pub fn cpf9_sync_sp5_production_gate_fixture() -> Option<Cpf9SyncSp5ProductionGateFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf9-sync-sp5-production-gate-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf9_sync_sp5_production_gate_status() -> Cpf9SyncSp5ProductionGateStatus {
    let fixture = cpf9_sync_sp5_production_gate_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF9_SYNC_SP5_PRODUCTION_GATE_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf9SyncSp5ProductionGateFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf9SyncSp5ProductionGateStatus {
        contract,
        production_gate_mock_smoke_ready: ready(|f| f.production_gate_mock_smoke)
            && production_gate_mock_smoke_ready(),
        production_gate_field_operator_scripts_ready: ready(|f| {
            f.production_gate_field_operator_scripts
        })
            && production_gate_field_operator_scripts_ready(),
        production_gate_field_full_env_ready: ready(|f| f.production_gate_field_full_env)
            && production_gate_field_full_env_ready(),
        sync_pwa_strict_env: CPF9_SYNC_PWA_STRICT_ENV.to_string(),
        production_gate_field_full_env: CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL_ENV.to_string(),
        production_gate_field_contract: CPF9_SYNC_PRODUCTION_GATE_FIELD_CONTRACT.to_string(),
    }
}

pub fn cpf9_sync_sp5_production_gate_ready() -> bool {
    let st = cpf9_sync_sp5_production_gate_status();
    cpf9_sync_sp5_production_gate_fixture()
        .is_some_and(|f| f.contract == CPF9_SYNC_SP5_PRODUCTION_GATE_CONTRACT)
        && st.production_gate_mock_smoke_ready
        && st.production_gate_field_operator_scripts_ready
        && st.production_gate_field_full_env_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf9_sync_sp5_fixture_parses() {
        let f = cpf9_sync_sp5_production_gate_fixture().expect("fixture");
        assert_eq!(f.contract, CPF9_SYNC_SP5_PRODUCTION_GATE_CONTRACT);
    }

    #[test]
    fn cpf9_sync_sp5_production_gate_gate() {
        assert!(cpf9_sync_sp5_production_gate_ready());
    }
}
