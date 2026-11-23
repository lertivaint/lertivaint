//! CPF Intel saha program kapanışı — tüketici yüzey + CPF-12 Intel + PROGRAM-R-7.

use serde::{Deserialize, Serialize};

pub const CPF_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT: &str = "cpf-intel-field-program-signoff-v1";
pub const CPF_INTEL_FIELD_PROGRAM_CHAIN_CONTRACT: &str = "cpf-intel-field-program-chain-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfIntelFieldProgramSignoffFixture {
    pub contract: String,
    pub depends_on: String,
    pub program_signoff_contract: String,
    pub consumer_surface_contract: String,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfIntelFieldProgramSignoffStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf_intel_field_program_ready: bool,
    pub cpf12_intel_field_ready: bool,
    pub consumer_surface_program_ready: bool,
    pub cpf_program_r7_ready: bool,
    pub program_signoff_contract: String,
    pub consumer_surface_contract: String,
    pub intel_field_program_chain_contract: String,
}

pub fn cpf_intel_field_program_signoff_fixture() -> Option<CpfIntelFieldProgramSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf-intel-field-program-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn intel_program_verify_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf-intel-field-program-signoff.mjs"
    ));
    const CHAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf-intel-field-program-chain.mjs"
    ));
    SCRIPT.contains("verify-cpf-consumer-surface-program.mjs")
        && SCRIPT.contains("verify-cpf12-intel-field-signoff.mjs")
        && SCRIPT.contains("verify-cpfprogramr7-program-signoff.mjs")
        && CHAIN.contains(CPF_INTEL_FIELD_PROGRAM_CHAIN_CONTRACT)
}

pub fn cpf_intel_field_program_signoff_status() -> CpfIntelFieldProgramSignoffStatus {
    let fixture = cpf_intel_field_program_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT.to_string());
    let program_signoff_contract = fixture
        .as_ref()
        .map(|f| f.program_signoff_contract.clone())
        .unwrap_or_else(|| crate::CPFPROGRAMR7_SIGNOFF_CONTRACT.to_string());
    let consumer_surface_contract = fixture
        .as_ref()
        .map(|f| f.consumer_surface_contract.clone())
        .unwrap_or_else(|| crate::CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT.to_string());
    let ready = |flag: fn(&CpfIntelFieldProgramSignoffFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    let consumer_surface_program_ready = ready(|f| {
        f.consumer_surface_contract == crate::CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT
    }) && crate::cpf_consumer_surface_program_ready();
    let cpf12_intel_dep = fixture
        .as_ref()
        .is_some_and(|f| f.depends_on == "cpf12-intel-field-signoff-v1");
    let cpf12_intel_field_ready = cpf12_intel_dep
        && fs::intel_cpf12_signoff_documented();
    let cpf_program_r7_ready = program_signoff_contract == crate::CPFPROGRAMR7_SIGNOFF_CONTRACT
        && crate::cpfprogramr7_competitor_contract_ready();
    let program_parity_gate_ready =
        ready(|f| f.program_parity_gate) && intel_program_verify_documented();
    let cpf_intel_field_program_ready = program_parity_gate_ready
        && cpf12_intel_field_ready
        && consumer_surface_program_ready
        && cpf_program_r7_ready;
    CpfIntelFieldProgramSignoffStatus {
        contract,
        program_parity_gate_ready,
        cpf_intel_field_program_ready,
        cpf12_intel_field_ready,
        consumer_surface_program_ready,
        cpf_program_r7_ready,
        program_signoff_contract,
        consumer_surface_contract,
        intel_field_program_chain_contract: CPF_INTEL_FIELD_PROGRAM_CHAIN_CONTRACT.to_string(),
    }
}

mod fs {
    pub fn intel_cpf12_signoff_documented() -> bool {
        const SCRIPT: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../scripts/verify-cpf12-intel-field-signoff.mjs"
        ));
        SCRIPT.contains("verify-cpf12-mobile.mjs")
            && SCRIPT.contains("shell_cpf12_intel_field_signoff_parity_status")
            && SCRIPT.contains("cpf12_intel_field_signoff.rs")
    }
}

pub fn cpf_intel_field_program_signoff_ready() -> bool {
    let st = cpf_intel_field_program_signoff_status();
    cpf_intel_field_program_signoff_fixture()
        .is_some_and(|f| f.contract == CPF_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT)
        && st.cpf_intel_field_program_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf_intel_field_program_fixture_parses() {
        let f = cpf_intel_field_program_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT);
        assert_eq!(f.depends_on, "cpf12-intel-field-signoff-v1");
    }

    #[test]
    fn cpf_intel_field_program_gate() {
        assert!(cpf_intel_field_program_signoff_ready());
    }
}