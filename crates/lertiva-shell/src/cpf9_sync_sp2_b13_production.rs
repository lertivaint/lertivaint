//! CPF-9 SP-2 — B13 iki cihaz round-trip tam operatör saha yolu.

use crate::cpf9r7_signoff::cpf9r7_competitor_contract_ready;
use serde::{Deserialize, Serialize};

pub const CPF9_SYNC_SP2_B13_PRODUCTION_CONTRACT: &str = "cpf9-sync-sp2-b13-production-v1";
pub const CPF9_B13_FIELD_ROUNDTRIP_FULL_ENV: &str = "CPF9_B13_FIELD_ROUNDTRIP_FULL";

const CPF9_SYNC_B13_FIELD_CONTRACT: &str = "cpf9-sync-b13-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9SyncSp2B13ProductionFixture {
    pub contract: String,
    pub sync_product_ci_release: bool,
    pub b13_field_operator_scripts: bool,
    pub roundtrip_field_full_env: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9SyncSp2B13ProductionStatus {
    pub contract: String,
    pub sync_product_ci_release_ready: bool,
    pub b13_field_operator_scripts_ready: bool,
    pub roundtrip_field_full_env_ready: bool,
    pub b13_field_roundtrip_full_env: String,
    pub b13_field_contract: String,
}

fn sync_product_ci_release_ready() -> bool {
    const WF: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.github/workflows/check.yml"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/run-sync-pwa-product-smoke.sh"
    ));
    WF.contains("sync-pwa-product")
        && WF.contains("run-sync-pwa-product-smoke.sh")
        && SMOKE.contains("lertiva-sync B13")
}

fn b13_field_operator_scripts_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-b13-field-smoke.sh"
    ));
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-b13-field-probe.mjs"
    ));
    SCRIPT.contains(CPF9_SYNC_B13_FIELD_CONTRACT)
        && SCRIPT.contains("cpf9-b13-field-last.json")
        && SCRIPT.contains("verify-b13-sync-mvp.mjs")
        && PROBE.contains(CPF9_SYNC_B13_FIELD_CONTRACT)
        && PROBE.contains("roundtrip_profile_a")
}

fn roundtrip_field_full_env_ready() -> bool {
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-b13-field-probe.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-b13-field-smoke.sh"
    ));
    const PLAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF9_SYNC_FIELD_100_PLAN.md"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF9_SYNC_100.md"
    ));
    PROBE.contains(CPF9_B13_FIELD_ROUNDTRIP_FULL_ENV)
        && PROBE.contains("b13_roundtrip_field_full")
        && SMOKE.contains(CPF9_B13_FIELD_ROUNDTRIP_FULL_ENV)
        && PLAN.contains(CPF9_B13_FIELD_ROUNDTRIP_FULL_ENV)
        && DOC.contains(CPF9_B13_FIELD_ROUNDTRIP_FULL_ENV)
}

pub fn cpf9_sync_sp2_b13_production_fixture() -> Option<Cpf9SyncSp2B13ProductionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf9-sync-sp2-b13-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf9_sync_sp2_b13_production_status() -> Cpf9SyncSp2B13ProductionStatus {
    let fixture = cpf9_sync_sp2_b13_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF9_SYNC_SP2_B13_PRODUCTION_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf9SyncSp2B13ProductionFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let program_floor = cpf9r7_competitor_contract_ready();
    Cpf9SyncSp2B13ProductionStatus {
        contract,
        sync_product_ci_release_ready: ready(|f| f.sync_product_ci_release)
            && sync_product_ci_release_ready()
            && program_floor,
        b13_field_operator_scripts_ready: ready(|f| f.b13_field_operator_scripts)
            && b13_field_operator_scripts_ready(),
        roundtrip_field_full_env_ready: ready(|f| f.roundtrip_field_full_env)
            && roundtrip_field_full_env_ready(),
        b13_field_roundtrip_full_env: CPF9_B13_FIELD_ROUNDTRIP_FULL_ENV.to_string(),
        b13_field_contract: CPF9_SYNC_B13_FIELD_CONTRACT.to_string(),
    }
}

pub fn cpf9_sync_sp2_b13_production_ready() -> bool {
    let st = cpf9_sync_sp2_b13_production_status();
    cpf9_sync_sp2_b13_production_fixture()
        .is_some_and(|f| f.contract == CPF9_SYNC_SP2_B13_PRODUCTION_CONTRACT)
        && st.sync_product_ci_release_ready
        && st.b13_field_operator_scripts_ready
        && st.roundtrip_field_full_env_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf9_sync_sp2_fixture_parses() {
        let f = cpf9_sync_sp2_b13_production_fixture().expect("fixture");
        assert_eq!(f.contract, CPF9_SYNC_SP2_B13_PRODUCTION_CONTRACT);
    }

    #[test]
    fn cpf9_sync_sp2_b13_production_gate() {
        assert!(cpf9_sync_sp2_b13_production_ready());
    }
}
