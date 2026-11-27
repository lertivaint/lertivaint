//! CPF-11 Intel günlük sürücü — CPF-10 Intel + Lertiva + CPF11R-7.

use serde::{Deserialize, Serialize};

pub const CPF11_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf11-intel-field-signoff-v1";
pub const CPF11_INTEL_FIELD_CHAIN_CONTRACT: &str = "cpf11-intel-field-chain-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf11IntelFieldSignoffFixture {
    pub contract: String,
    pub depends_on: String,
    pub lertiva_contract: String,
    pub program_signoff_contract: String,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf11IntelFieldSignoffStatus {
    pub contract: String,
    pub intel_field_program_chain_contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf11_intel_field_signoff_ready: bool,
    pub cpf10_intel_field_signoff_ready: bool,
    pub lertiva_field_signoff_ready: bool,
    pub cpf11_lertiva_program_ready: bool,
    pub cpf11r7_program_ready: bool,
    pub depends_on: String,
    pub lertiva_contract: String,
    pub program_signoff_contract: String,
}

pub fn cpf11_intel_field_signoff_fixture() -> Option<Cpf11IntelFieldSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf11-intel-field-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf11_intel_verify_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf11-intel-field-signoff.mjs"
    ));
    const CHAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf11-intel-field-chain.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf11-intel-field-signoff-smoke.sh"
    ));
    SCRIPT.contains("verify-cpf10-intel-field-signoff.mjs")
        && SCRIPT.contains("verify-cpf11-lertiva-integration.mjs")
        && SCRIPT.contains("verify-cpf11r7-program-signoff.mjs")
        && SCRIPT.contains("shell_cpf11_intel_field_signoff_parity_status")
        && CHAIN.contains(CPF11_INTEL_FIELD_CHAIN_CONTRACT)
        && SMOKE.contains("verify-cpf11-intel-field-signoff.mjs")
}

fn cpf11_lertiva_documented() -> bool {
    const OPS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/MAC_EXPLORER_OPERATIONS.md"
    ));
    const LERTIVA: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/LERTIVA_COMPETITOR_PARITY.md"
    ));
    OPS.contains("verify-cpf11-lertiva-integration.mjs")
        && LERTIVA.contains("verify-cpf11-intel-field-signoff.mjs")
        && LERTIVA.contains(CPF11_INTEL_FIELD_CHAIN_CONTRACT)
}

pub fn cpf11_intel_field_signoff_status() -> Cpf11IntelFieldSignoffStatus {
    let fixture = cpf11_intel_field_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF11_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let depends_on = fixture
        .as_ref()
        .map(|f| f.depends_on.clone())
        .unwrap_or_else(|| crate::CPF10_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let lertiva_contract = fixture
        .as_ref()
        .map(|f| f.lertiva_contract.clone())
        .unwrap_or_else(|| "cpf11-lertiva-v1".to_string());
    let program_signoff_contract = fixture
        .as_ref()
        .map(|f| f.program_signoff_contract.clone())
        .unwrap_or_else(|| crate::CPF11R7_SIGNOFF_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf11IntelFieldSignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf10_dep = depends_on == crate::CPF10_INTEL_FIELD_SIGNOFF_CONTRACT;
    let cpf10_intel_field_signoff_ready = cpf10_dep && crate::cpf10_intel_field_signoff_ready();
    let lertiva_dep = lertiva_contract == "cpf11-lertiva-v1";
    let lertiva_field_signoff_ready = lertiva_dep
        && crate::cpf11_lertiva_r1_field_ready()
        && lertiva_bridge::cpf11_zip_arc_page_contract_ready();
    let cpf11_lertiva_program_ready = cpf11_lertiva_documented()
        && lertiva_dep
        && program_signoff_contract == crate::CPF11R7_SIGNOFF_CONTRACT
        && crate::cpf11r7_competitor_contract_ready();
    let cpf11r7_program_ready = crate::cpf11r7_competitor_contract_ready();
    let program_parity_gate_ready =
        ready(|f| f.program_parity_gate) && cpf11_intel_verify_documented();
    let cpf11_intel_field_signoff_ready = program_parity_gate_ready
        && cpf10_intel_field_signoff_ready
        && lertiva_field_signoff_ready
        && cpf11_lertiva_program_ready
        && cpf11r7_program_ready;
    Cpf11IntelFieldSignoffStatus {
        contract,
        intel_field_program_chain_contract: CPF11_INTEL_FIELD_CHAIN_CONTRACT.to_string(),
        program_parity_gate_ready,
        cpf11_intel_field_signoff_ready,
        cpf10_intel_field_signoff_ready,
        lertiva_field_signoff_ready,
        cpf11_lertiva_program_ready,
        cpf11r7_program_ready,
        depends_on,
        lertiva_contract,
        program_signoff_contract,
    }
}

pub fn cpf11_intel_field_signoff_ready() -> bool {
    let st = cpf11_intel_field_signoff_status();
    cpf11_intel_field_signoff_fixture()
        .is_some_and(|f| f.contract == CPF11_INTEL_FIELD_SIGNOFF_CONTRACT)
        && st.cpf11_intel_field_signoff_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf11_intel_field_fixture_contract() {
        let f = cpf11_intel_field_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF11_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert_eq!(f.depends_on, "cpf10-intel-field-signoff-v1");
    }

    #[test]
    fn cpf11_intel_field_status_smoke() {
        let st = cpf11_intel_field_signoff_status();
        assert_eq!(st.contract, CPF11_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert!(st.program_parity_gate_ready);
    }
}
