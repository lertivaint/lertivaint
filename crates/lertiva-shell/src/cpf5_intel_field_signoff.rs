//! CPF-5 Intel günlük sürücü — CPF-4 Intel + sandbox security + R-7.

use serde::{Deserialize, Serialize};

pub const CPF5_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf5-intel-field-signoff-v1";
pub const CPF5_INTEL_FIELD_CHAIN_CONTRACT: &str = "cpf5-intel-field-chain-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5IntelFieldSignoffFixture {
    pub contract: String,
    pub depends_on: String,
    pub sandbox_field_contract: String,
    pub program_signoff_contract: String,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5IntelFieldSignoffStatus {
    pub contract: String,
    pub intel_field_program_chain_contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf5_intel_field_signoff_ready: bool,
    pub cpf4_intel_field_signoff_ready: bool,
    pub sandbox_field_signoff_ready: bool,
    pub cpf5_sandbox_security_ready: bool,
    pub cpf5r7_program_ready: bool,
    pub depends_on: String,
    pub sandbox_field_contract: String,
    pub program_signoff_contract: String,
}

pub fn cpf5_intel_field_signoff_fixture() -> Option<Cpf5IntelFieldSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5-intel-field-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf5_intel_verify_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf5-intel-field-signoff.mjs"
    ));
    const CHAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf5-intel-field-chain.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf5-intel-field-signoff-smoke.sh"
    ));
    SCRIPT.contains("verify-cpf4-intel-field-signoff.mjs")
        && SCRIPT.contains("verify-cpf5-sandbox-security.mjs")
        && SCRIPT.contains("verify-cpf5r7-program-signoff.mjs")
        && SCRIPT.contains("shell_cpf5_intel_field_signoff_parity_status")
        && CHAIN.contains(CPF5_INTEL_FIELD_CHAIN_CONTRACT)
        && SMOKE.contains("verify-cpf5-intel-field-signoff.mjs")
}

fn cpf5_sandbox_security_documented() -> bool {
    const OPS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/MAC_EXPLORER_OPERATIONS.md"
    ));
    OPS.contains("verify-cpf5-sandbox-security.mjs")
        && OPS.contains("cpf5-sandbox-field-100-signoff")
}

pub fn cpf5_intel_field_signoff_status() -> Cpf5IntelFieldSignoffStatus {
    let fixture = cpf5_intel_field_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let depends_on = fixture
        .as_ref()
        .map(|f| f.depends_on.clone())
        .unwrap_or_else(|| crate::CPF4_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let sandbox_field_contract = fixture
        .as_ref()
        .map(|f| f.sandbox_field_contract.clone())
        .unwrap_or_else(|| crate::CPF5_SANDBOX_FIELD_100_SIGNOFF_CONTRACT.to_string());
    let program_signoff_contract = fixture
        .as_ref()
        .map(|f| f.program_signoff_contract.clone())
        .unwrap_or_else(|| crate::CPF5_SANDBOX_R6_PROGRAM_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf5IntelFieldSignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf4_dep = depends_on == crate::CPF4_INTEL_FIELD_SIGNOFF_CONTRACT;
    let cpf4_intel_field_signoff_ready = cpf4_dep && crate::cpf4_intel_field_signoff_ready();
    let sandbox_field_dep =
        sandbox_field_contract == crate::CPF5_SANDBOX_FIELD_100_SIGNOFF_CONTRACT;
    let sandbox_field_signoff_ready =
        (!sandbox_field_dep || crate::cpf5_sandbox_sf6_field_100_ready()) && sandbox_field_dep;
    let cpf5_sandbox_security_ready = cpf5_sandbox_security_documented();
    let cpf5r7_program_ready = crate::cpf5r7_competitor_contract_ready();
    let r6_ready = program_signoff_contract == crate::CPF5_SANDBOX_R6_PROGRAM_CONTRACT
        && crate::cpf5_sandbox_r6_program_field_ready();
    let program_parity_gate_ready =
        ready(|f| f.program_parity_gate) && cpf5_intel_verify_documented();
    let cpf5_intel_field_signoff_ready = program_parity_gate_ready
        && cpf4_intel_field_signoff_ready
        && sandbox_field_signoff_ready
        && cpf5_sandbox_security_ready
        && cpf5r7_program_ready
        && r6_ready;
    Cpf5IntelFieldSignoffStatus {
        contract,
        intel_field_program_chain_contract: CPF5_INTEL_FIELD_CHAIN_CONTRACT.to_string(),
        program_parity_gate_ready,
        cpf5_intel_field_signoff_ready,
        cpf4_intel_field_signoff_ready,
        sandbox_field_signoff_ready,
        cpf5_sandbox_security_ready,
        cpf5r7_program_ready,
        depends_on,
        sandbox_field_contract,
        program_signoff_contract,
    }
}

pub fn cpf5_intel_field_signoff_ready() -> bool {
    let st = cpf5_intel_field_signoff_status();
    cpf5_intel_field_signoff_fixture()
        .is_some_and(|f| f.contract == CPF5_INTEL_FIELD_SIGNOFF_CONTRACT)
        && st.cpf5_intel_field_signoff_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5_intel_field_fixture_contract() {
        let f = cpf5_intel_field_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert_eq!(f.depends_on, "cpf4-intel-field-signoff-v1");
    }

    #[test]
    fn cpf5_intel_field_status_smoke() {
        let st = cpf5_intel_field_signoff_status();
        assert_eq!(st.contract, CPF5_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert!(st.program_parity_gate_ready);
    }
}
