//! CPF-9 Intel günlük sürücü — CPF-8 Intel + Sync/PWA + CPF9R-7.

use serde::{Deserialize, Serialize};

pub const CPF9_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf9-intel-field-signoff-v1";
pub const CPF9_INTEL_FIELD_CHAIN_CONTRACT: &str = "cpf9-intel-field-chain-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9IntelFieldSignoffFixture {
    pub contract: String,
    pub depends_on: String,
    pub sync_pwa_contract: String,
    pub program_signoff_contract: String,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9IntelFieldSignoffStatus {
    pub contract: String,
    pub intel_field_program_chain_contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf9_intel_field_signoff_ready: bool,
    pub cpf8_intel_field_signoff_ready: bool,
    pub sync_field_signoff_ready: bool,
    pub cpf9_sync_pwa_program_ready: bool,
    pub cpf9r7_program_ready: bool,
    pub depends_on: String,
    pub sync_pwa_contract: String,
    pub program_signoff_contract: String,
}

pub fn cpf9_intel_field_signoff_fixture() -> Option<Cpf9IntelFieldSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf9-intel-field-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf9_intel_verify_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf9-intel-field-signoff.mjs"
    ));
    const CHAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf9-intel-field-chain.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-intel-field-signoff-smoke.sh"
    ));
    SCRIPT.contains("verify-cpf8-intel-field-signoff.mjs")
        && SCRIPT.contains("verify-cpf9-sync-pwa.mjs")
        && SCRIPT.contains("verify-cpf9r7-program-signoff.mjs")
        && SCRIPT.contains("shell_cpf9_intel_field_signoff_parity_status")
        && CHAIN.contains(CPF9_INTEL_FIELD_CHAIN_CONTRACT)
        && SMOKE.contains("verify-cpf9-intel-field-signoff.mjs")
}

fn cpf9_sync_pwa_documented() -> bool {
    const OPS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/MAC_EXPLORER_OPERATIONS.md"
    ));
    const SYNC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF9_SYNC_100.md"
    ));
    OPS.contains("verify-cpf9-sync-pwa.mjs")
        && SYNC.contains(crate::CPF9_SYNC_FIELD_100_SIGNOFF_CONTRACT)
}

pub fn cpf9_intel_field_signoff_status() -> Cpf9IntelFieldSignoffStatus {
    let fixture = cpf9_intel_field_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF9_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let depends_on = fixture
        .as_ref()
        .map(|f| f.depends_on.clone())
        .unwrap_or_else(|| crate::CPF8_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let sync_pwa_contract = fixture
        .as_ref()
        .map(|f| f.sync_pwa_contract.clone())
        .unwrap_or_else(|| "cpf9-sync-pwa-v1".to_string());
    let program_signoff_contract = fixture
        .as_ref()
        .map(|f| f.program_signoff_contract.clone())
        .unwrap_or_else(|| crate::CPF9R7_SIGNOFF_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf9IntelFieldSignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf8_dep = depends_on == crate::CPF8_INTEL_FIELD_SIGNOFF_CONTRACT;
    let cpf8_intel_field_signoff_ready = cpf8_dep && crate::cpf8_intel_field_signoff_ready();
    let sync_dep = sync_pwa_contract == "cpf9-sync-pwa-v1";
    let sync_field_signoff_ready =
        (!sync_dep || crate::cpf9_sync_field_100_signoff_ready()) && sync_dep;
    let cpf9_sync_pwa_program_ready = cpf9_sync_pwa_documented()
        && sync_dep
        && program_signoff_contract == crate::CPF9R7_SIGNOFF_CONTRACT
        && crate::cpf9r7_competitor_contract_ready();
    let cpf9r7_program_ready = crate::cpf9r7_competitor_contract_ready();
    let program_parity_gate_ready =
        ready(|f| f.program_parity_gate) && cpf9_intel_verify_documented();
    let cpf9_intel_field_signoff_ready = program_parity_gate_ready
        && cpf8_intel_field_signoff_ready
        && sync_field_signoff_ready
        && cpf9_sync_pwa_program_ready
        && cpf9r7_program_ready;
    Cpf9IntelFieldSignoffStatus {
        contract,
        intel_field_program_chain_contract: CPF9_INTEL_FIELD_CHAIN_CONTRACT.to_string(),
        program_parity_gate_ready,
        cpf9_intel_field_signoff_ready,
        cpf8_intel_field_signoff_ready,
        sync_field_signoff_ready,
        cpf9_sync_pwa_program_ready,
        cpf9r7_program_ready,
        depends_on,
        sync_pwa_contract,
        program_signoff_contract,
    }
}

pub fn cpf9_intel_field_signoff_ready() -> bool {
    let st = cpf9_intel_field_signoff_status();
    cpf9_intel_field_signoff_fixture()
        .is_some_and(|f| f.contract == CPF9_INTEL_FIELD_SIGNOFF_CONTRACT)
        && st.cpf9_intel_field_signoff_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf9_intel_field_fixture_contract() {
        let f = cpf9_intel_field_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF9_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert_eq!(f.depends_on, "cpf8-intel-field-signoff-v1");
    }

    #[test]
    fn cpf9_intel_field_status_smoke() {
        let st = cpf9_intel_field_signoff_status();
        assert_eq!(st.contract, CPF9_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert!(st.program_parity_gate_ready);
    }
}
