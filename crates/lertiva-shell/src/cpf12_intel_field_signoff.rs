//! CPF-12 Intel günlük sürücü — CPF-11 Intel + Mobil + CPF12R-7 (CPF-1…12 kapanış).

use serde::{Deserialize, Serialize};

pub const CPF12_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf12-intel-field-signoff-v1";
pub const CPF12_INTEL_FIELD_CHAIN_CONTRACT: &str = "cpf12-intel-field-chain-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf12IntelFieldSignoffFixture {
    pub contract: String,
    pub depends_on: String,
    pub mobile_contract: String,
    pub program_signoff_contract: String,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf12IntelFieldSignoffStatus {
    pub contract: String,
    pub intel_field_program_chain_contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf12_intel_field_signoff_ready: bool,
    pub cpf11_intel_field_signoff_ready: bool,
    pub mobile_field_signoff_ready: bool,
    pub cpf12_mobile_program_ready: bool,
    pub cpf12r7_program_ready: bool,
    pub depends_on: String,
    pub mobile_contract: String,
    pub program_signoff_contract: String,
}

pub fn cpf12_intel_field_signoff_fixture() -> Option<Cpf12IntelFieldSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf12-intel-field-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf12_intel_verify_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf12-intel-field-signoff.mjs"
    ));
    const CHAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf12-intel-field-chain.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf12-intel-field-signoff-smoke.sh"
    ));
    SCRIPT.contains("verify-cpf11-intel-field-signoff.mjs")
        && SCRIPT.contains("verify-cpf12-mobile.mjs")
        && SCRIPT.contains("verify-cpf12r7-program-signoff.mjs")
        && SCRIPT.contains("shell_cpf12_intel_field_signoff_parity_status")
        && CHAIN.contains(CPF12_INTEL_FIELD_CHAIN_CONTRACT)
        && SMOKE.contains("verify-cpf12-intel-field-signoff.mjs")
}

fn cpf12_mobile_documented() -> bool {
    const OPS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/MAC_EXPLORER_OPERATIONS.md"
    ));
    const MOBILE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/MOBILE_COMPETITOR_PARITY.md"
    ));
    OPS.contains("verify-cpf12-mobile.mjs")
        && MOBILE.contains("verify-cpf12-intel-field-signoff.mjs")
        && MOBILE.contains(CPF12_INTEL_FIELD_CHAIN_CONTRACT)
}

pub fn cpf12_intel_field_signoff_status() -> Cpf12IntelFieldSignoffStatus {
    let fixture = cpf12_intel_field_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF12_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let depends_on = fixture
        .as_ref()
        .map(|f| f.depends_on.clone())
        .unwrap_or_else(|| crate::CPF11_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let mobile_contract = fixture
        .as_ref()
        .map(|f| f.mobile_contract.clone())
        .unwrap_or_else(|| "cpf12-mobile-v1".to_string());
    let program_signoff_contract = fixture
        .as_ref()
        .map(|f| f.program_signoff_contract.clone())
        .unwrap_or_else(|| crate::CPF12R7_SIGNOFF_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf12IntelFieldSignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf11_dep = depends_on == crate::CPF11_INTEL_FIELD_SIGNOFF_CONTRACT;
    let cpf11_intel_field_signoff_ready = cpf11_dep && crate::cpf11_intel_field_signoff_ready();
    let mobile_dep = mobile_contract == "cpf12-mobile-v1";
    let mobile_field_signoff_ready = mobile_dep
        && crate::cpf12_mobile_r1_field_ready()
        && lertiva_mobile::cpf12_competitor_contract_ready();
    let cpf12_mobile_program_ready = cpf12_mobile_documented()
        && mobile_dep
        && program_signoff_contract == crate::CPF12R7_SIGNOFF_CONTRACT
        && crate::cpf12r7_competitor_contract_ready();
    let cpf12r7_program_ready = crate::cpf12r7_competitor_contract_ready();
    let program_parity_gate_ready =
        ready(|f| f.program_parity_gate) && cpf12_intel_verify_documented();
    let cpf12_intel_field_signoff_ready = program_parity_gate_ready
        && cpf11_intel_field_signoff_ready
        && mobile_field_signoff_ready
        && cpf12_mobile_program_ready
        && cpf12r7_program_ready;
    Cpf12IntelFieldSignoffStatus {
        contract,
        intel_field_program_chain_contract: CPF12_INTEL_FIELD_CHAIN_CONTRACT.to_string(),
        program_parity_gate_ready,
        cpf12_intel_field_signoff_ready,
        cpf11_intel_field_signoff_ready,
        mobile_field_signoff_ready,
        cpf12_mobile_program_ready,
        cpf12r7_program_ready,
        depends_on,
        mobile_contract,
        program_signoff_contract,
    }
}

pub fn cpf12_intel_field_signoff_ready() -> bool {
    let st = cpf12_intel_field_signoff_status();
    cpf12_intel_field_signoff_fixture()
        .is_some_and(|f| f.contract == CPF12_INTEL_FIELD_SIGNOFF_CONTRACT)
        && st.cpf12_intel_field_signoff_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf12_intel_field_fixture_contract() {
        let f = cpf12_intel_field_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF12_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert_eq!(f.depends_on, "cpf11-intel-field-signoff-v1");
    }

    #[test]
    fn cpf12_intel_field_status_smoke() {
        let st = cpf12_intel_field_signoff_status();
        assert_eq!(st.contract, CPF12_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert!(st.program_parity_gate_ready);
    }
}
