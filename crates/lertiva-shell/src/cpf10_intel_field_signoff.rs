//! CPF-10 Intel günlük sürücü — CPF-9 Intel + Dağıtım + CPF10R-7.

use serde::{Deserialize, Serialize};

pub const CPF10_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf10-intel-field-signoff-v1";
pub const CPF10_INTEL_FIELD_CHAIN_CONTRACT: &str = "cpf10-intel-field-chain-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf10IntelFieldSignoffFixture {
    pub contract: String,
    pub depends_on: String,
    pub distribution_contract: String,
    pub program_signoff_contract: String,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf10IntelFieldSignoffStatus {
    pub contract: String,
    pub intel_field_program_chain_contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf10_intel_field_signoff_ready: bool,
    pub cpf9_intel_field_signoff_ready: bool,
    pub distribution_field_signoff_ready: bool,
    pub cpf10_distribution_program_ready: bool,
    pub cpf10r7_program_ready: bool,
    pub depends_on: String,
    pub distribution_contract: String,
    pub program_signoff_contract: String,
}

pub fn cpf10_intel_field_signoff_fixture() -> Option<Cpf10IntelFieldSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf10-intel-field-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf10_intel_verify_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf10-intel-field-signoff.mjs"
    ));
    const CHAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf10-intel-field-chain.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf10-intel-field-signoff-smoke.sh"
    ));
    SCRIPT.contains("verify-cpf9-intel-field-signoff.mjs")
        && SCRIPT.contains("verify-cpf10-distribution.mjs")
        && SCRIPT.contains("verify-cpf10r7-program-signoff.mjs")
        && SCRIPT.contains("shell_cpf10_intel_field_signoff_parity_status")
        && CHAIN.contains(CPF10_INTEL_FIELD_CHAIN_CONTRACT)
        && SMOKE.contains("verify-cpf10-intel-field-signoff.mjs")
}

fn cpf10_distribution_documented() -> bool {
    const OPS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/MAC_EXPLORER_OPERATIONS.md"
    ));
    const DIST: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/DISTRIBUTION_COMPETITOR_PARITY.md"
    ));
    OPS.contains("verify-cpf10-distribution.mjs")
        && DIST.contains("verify-cpf10-intel-field-signoff.mjs")
        && DIST.contains(CPF10_INTEL_FIELD_CHAIN_CONTRACT)
}

pub fn cpf10_intel_field_signoff_status() -> Cpf10IntelFieldSignoffStatus {
    let fixture = cpf10_intel_field_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF10_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let depends_on = fixture
        .as_ref()
        .map(|f| f.depends_on.clone())
        .unwrap_or_else(|| crate::CPF9_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let distribution_contract = fixture
        .as_ref()
        .map(|f| f.distribution_contract.clone())
        .unwrap_or_else(|| "cpf10-distribution-v1".to_string());
    let program_signoff_contract = fixture
        .as_ref()
        .map(|f| f.program_signoff_contract.clone())
        .unwrap_or_else(|| crate::CPF10R7_SIGNOFF_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf10IntelFieldSignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf9_dep = depends_on == crate::CPF9_INTEL_FIELD_SIGNOFF_CONTRACT;
    let cpf9_intel_field_signoff_ready = cpf9_dep && crate::cpf9_intel_field_signoff_ready();
    let dist_dep = distribution_contract == "cpf10-distribution-v1";
    let distribution_field_signoff_ready = dist_dep
        && crate::cpf10_distribution_r1_field_ready()
        && lertiva_core::distribution::cpf10_distribution_contract_ready();
    let cpf10_distribution_program_ready = cpf10_distribution_documented()
        && dist_dep
        && program_signoff_contract == crate::CPF10R7_SIGNOFF_CONTRACT
        && crate::cpf10r7_competitor_contract_ready();
    let cpf10r7_program_ready = crate::cpf10r7_competitor_contract_ready();
    let program_parity_gate_ready =
        ready(|f| f.program_parity_gate) && cpf10_intel_verify_documented();
    let cpf10_intel_field_signoff_ready = program_parity_gate_ready
        && cpf9_intel_field_signoff_ready
        && distribution_field_signoff_ready
        && cpf10_distribution_program_ready
        && cpf10r7_program_ready;
    Cpf10IntelFieldSignoffStatus {
        contract,
        intel_field_program_chain_contract: CPF10_INTEL_FIELD_CHAIN_CONTRACT.to_string(),
        program_parity_gate_ready,
        cpf10_intel_field_signoff_ready,
        cpf9_intel_field_signoff_ready,
        distribution_field_signoff_ready,
        cpf10_distribution_program_ready,
        cpf10r7_program_ready,
        depends_on,
        distribution_contract,
        program_signoff_contract,
    }
}

pub fn cpf10_intel_field_signoff_ready() -> bool {
    let st = cpf10_intel_field_signoff_status();
    cpf10_intel_field_signoff_fixture()
        .is_some_and(|f| f.contract == CPF10_INTEL_FIELD_SIGNOFF_CONTRACT)
        && st.cpf10_intel_field_signoff_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf10_intel_field_fixture_contract() {
        let f = cpf10_intel_field_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF10_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert_eq!(f.depends_on, "cpf9-intel-field-signoff-v1");
    }

    #[test]
    fn cpf10_intel_field_status_smoke() {
        let st = cpf10_intel_field_signoff_status();
        assert_eq!(st.contract, CPF10_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert!(st.program_parity_gate_ready);
    }
}
