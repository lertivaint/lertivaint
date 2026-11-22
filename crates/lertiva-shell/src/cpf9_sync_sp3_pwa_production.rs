//! CPF-9 SP-3 — PWA manifest + SW tam operatör install saha yolu.

use crate::cpf9_sync_sp2_b13_production::cpf9_sync_sp2_b13_production_ready;
use serde::{Deserialize, Serialize};

pub const CPF9_SYNC_SP3_PWA_PRODUCTION_CONTRACT: &str = "cpf9-sync-sp3-pwa-production-v1";
pub const CPF9_PWA_FIELD_INSTALL_FULL_ENV: &str = "CPF9_PWA_FIELD_INSTALL_FULL";

const CPF9_SYNC_PWA_FIELD_CONTRACT: &str = "cpf9-sync-pwa-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9SyncSp3PwaProductionFixture {
    pub contract: String,
    pub e13_program_verify_bundle: bool,
    pub pwa_field_operator_scripts: bool,
    pub pwa_install_field_full_env: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9SyncSp3PwaProductionStatus {
    pub contract: String,
    pub e13_program_verify_bundle_ready: bool,
    pub pwa_field_operator_scripts_ready: bool,
    pub pwa_install_field_full_env_ready: bool,
    pub pwa_field_install_full_env: String,
    pub pwa_field_contract: String,
}

fn e13_program_verify_bundle_ready() -> bool {
    const E13: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-e13-sync-pwa.mjs"
    ));
    const ADR: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/adr/467-e13-sync-pwa.md"
    ));
    const FIXTURE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/sync/cpf9-pwa-install-fixture.json"
    ));
    E13.contains("manifest.webmanifest")
        && ADR.contains("verify-e13-sync-pwa.mjs")
        && FIXTURE.contains("lertivaint-pwa-opt-in")
        && cpf9_sync_sp2_b13_production_ready()
}

fn pwa_field_operator_scripts_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-pwa-field-smoke.sh"
    ));
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-pwa-field-probe.mjs"
    ));
    SCRIPT.contains(CPF9_SYNC_PWA_FIELD_CONTRACT)
        && SCRIPT.contains("cpf9-pwa-field-last.json")
        && SCRIPT.contains("verify-e13-sync-pwa.mjs")
        && PROBE.contains(CPF9_SYNC_PWA_FIELD_CONTRACT)
        && PROBE.contains("expected_short_name")
}

fn pwa_install_field_full_env_ready() -> bool {
    const PROBE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-pwa-field-probe.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-pwa-field-smoke.sh"
    ));
    const PLAN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF9_SYNC_FIELD_100_PLAN.md"
    ));
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF9_SYNC_100.md"
    ));
    PROBE.contains(CPF9_PWA_FIELD_INSTALL_FULL_ENV)
        && PROBE.contains("pwa_install_field_full")
        && SMOKE.contains(CPF9_PWA_FIELD_INSTALL_FULL_ENV)
        && PLAN.contains(CPF9_PWA_FIELD_INSTALL_FULL_ENV)
        && DOC.contains(CPF9_PWA_FIELD_INSTALL_FULL_ENV)
}

pub fn cpf9_sync_sp3_pwa_production_fixture() -> Option<Cpf9SyncSp3PwaProductionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf9-sync-sp3-pwa-production-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf9_sync_sp3_pwa_production_status() -> Cpf9SyncSp3PwaProductionStatus {
    let fixture = cpf9_sync_sp3_pwa_production_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF9_SYNC_SP3_PWA_PRODUCTION_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf9SyncSp3PwaProductionFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf9SyncSp3PwaProductionStatus {
        contract,
        e13_program_verify_bundle_ready: ready(|f| f.e13_program_verify_bundle)
            && e13_program_verify_bundle_ready(),
        pwa_field_operator_scripts_ready: ready(|f| f.pwa_field_operator_scripts)
            && pwa_field_operator_scripts_ready(),
        pwa_install_field_full_env_ready: ready(|f| f.pwa_install_field_full_env)
            && pwa_install_field_full_env_ready(),
        pwa_field_install_full_env: CPF9_PWA_FIELD_INSTALL_FULL_ENV.to_string(),
        pwa_field_contract: CPF9_SYNC_PWA_FIELD_CONTRACT.to_string(),
    }
}

pub fn cpf9_sync_sp3_pwa_production_ready() -> bool {
    let st = cpf9_sync_sp3_pwa_production_status();
    cpf9_sync_sp3_pwa_production_fixture()
        .is_some_and(|f| f.contract == CPF9_SYNC_SP3_PWA_PRODUCTION_CONTRACT)
        && st.e13_program_verify_bundle_ready
        && st.pwa_field_operator_scripts_ready
        && st.pwa_install_field_full_env_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf9_sync_sp3_fixture_parses() {
        let f = cpf9_sync_sp3_pwa_production_fixture().expect("fixture");
        assert_eq!(f.contract, CPF9_SYNC_SP3_PWA_PRODUCTION_CONTRACT);
    }

    #[test]
    fn cpf9_sync_sp3_pwa_production_gate() {
        assert!(cpf9_sync_sp3_pwa_production_ready());
    }
}
