//! CPF-9 SP-4 — C13 competitor bundle tam operatör saha yolu.

use crate::cpf9_sync_sp3_pwa_production::cpf9_sync_sp3_pwa_production_ready;
use serde::{Deserialize, Serialize};

pub const CPF9_SYNC_SP4_C13_PRODUCTION_CONTRACT: &str = "cpf9-sync-sp4-c13-production-v1";
pub const CPF9_C13_FIELD_COMPETITOR_FULL_ENV: &str = "CPF9_C13_FIELD_COMPETITOR_FULL";

const CPF9_SYNC_C13_FIELD_CONTRACT: &str = "cpf9-sync-c13-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9SyncSp4C13ProductionFixture {
    pub contract: String,
    pub c13_competitor_verify_bundle: bool,
    pub c13_field_operator_scripts: bool,
    pub competitor_field_full_env: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9SyncSp4C13ProductionStatus {
    pub contract: String,
    pub c13_competitor_verify_bundle_ready: bool,
    pub c13_field_operator_scripts_ready: bool,
    pub competitor_field_full_env_ready: bool,
    pub c13_field_competitor_full_env: String,
    pub c13_field_contract: String,
}

fn c13_competitor_verify_bundle_ready() -> bool {
    const C13: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-c13-sync-competitor.mjs"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SYNC_COMPETITOR_PARITY.md"
    ));
    const FIXTURE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/sync/cpf9-c13-competitor-fixture.json"
    ));
    C13.contains("verify-b13-sync-mvp.mjs")
        && C13.contains("verify-product-finish-pf13-sync.mjs")
        && C13.contains("c13_")
        && DOC.contains("CPF-9")
        && DOC.contains("c13_sync_competitor_gate")
        && FIXTURE.contains("verify-c13-sync-competitor.mjs")
        && cpf9_sync_sp3_pwa_production_ready()
}

fn c13_field_operator_scripts_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-c13-field-smoke.sh"
    ));
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-c13-field-probe.mjs"
    ));
    SCRIPT.contains(CPF9_SYNC_C13_FIELD_CONTRACT)
        && SCRIPT.contains("cpf9-c13-field-last.json")
        && SCRIPT.contains("verify-c13-sync-competitor.mjs")
        && PROBE.contains(CPF9_SYNC_C13_FIELD_CONTRACT)
        && PROBE.contains("c13_competitor_field_full")
}

fn competitor_field_full_env_ready() -> bool {
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-c13-field-probe.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-c13-field-smoke.sh"
    ));
    const PLAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF9_SYNC_FIELD_100_PLAN.md"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF9_SYNC_100.md"
    ));
    PROBE.contains(CPF9_C13_FIELD_COMPETITOR_FULL_ENV)
        && PROBE.contains("c13_competitor_field_full")
        && SMOKE.contains(CPF9_C13_FIELD_COMPETITOR_FULL_ENV)
        && PLAN.contains(CPF9_C13_FIELD_COMPETITOR_FULL_ENV)
        && DOC.contains(CPF9_C13_FIELD_COMPETITOR_FULL_ENV)
}

pub fn cpf9_sync_sp4_c13_production_fixture() -> Option<Cpf9SyncSp4C13ProductionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf9-sync-sp4-c13-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf9_sync_sp4_c13_production_status() -> Cpf9SyncSp4C13ProductionStatus {
    let fixture = cpf9_sync_sp4_c13_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF9_SYNC_SP4_C13_PRODUCTION_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf9SyncSp4C13ProductionFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf9SyncSp4C13ProductionStatus {
        contract,
        c13_competitor_verify_bundle_ready: ready(|f| f.c13_competitor_verify_bundle)
            && c13_competitor_verify_bundle_ready(),
        c13_field_operator_scripts_ready: ready(|f| f.c13_field_operator_scripts)
            && c13_field_operator_scripts_ready(),
        competitor_field_full_env_ready: ready(|f| f.competitor_field_full_env)
            && competitor_field_full_env_ready(),
        c13_field_competitor_full_env: CPF9_C13_FIELD_COMPETITOR_FULL_ENV.to_string(),
        c13_field_contract: CPF9_SYNC_C13_FIELD_CONTRACT.to_string(),
    }
}

pub fn cpf9_sync_sp4_c13_production_ready() -> bool {
    let st = cpf9_sync_sp4_c13_production_status();
    cpf9_sync_sp4_c13_production_fixture()
        .is_some_and(|f| f.contract == CPF9_SYNC_SP4_C13_PRODUCTION_CONTRACT)
        && st.c13_competitor_verify_bundle_ready
        && st.c13_field_operator_scripts_ready
        && st.competitor_field_full_env_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf9_sync_sp4_fixture_parses() {
        let f = cpf9_sync_sp4_c13_production_fixture().expect("fixture");
        assert_eq!(f.contract, CPF9_SYNC_SP4_C13_PRODUCTION_CONTRACT);
    }

    #[test]
    fn cpf9_sync_sp4_c13_production_gate() {
        assert!(cpf9_sync_sp4_c13_production_ready());
    }
}
