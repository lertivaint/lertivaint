//! CPF-7 Intel günlük sürücü — CPF-6 Intel + uzantılar + CPF7R-7.

use serde::{Deserialize, Serialize};

pub const CPF7_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf7-intel-field-signoff-v1";
pub const CPF7_INTEL_FIELD_CHAIN_CONTRACT: &str = "cpf7-intel-field-chain-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7IntelFieldSignoffFixture {
    pub contract: String,
    pub depends_on: String,
    pub extensions_contract: String,
    pub program_signoff_contract: String,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7IntelFieldSignoffStatus {
    pub contract: String,
    pub intel_field_program_chain_contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf7_intel_field_signoff_ready: bool,
    pub cpf6_intel_field_signoff_ready: bool,
    pub extensions_field_signoff_ready: bool,
    pub cpf7_extensions_program_ready: bool,
    pub cpf7r7_program_ready: bool,
    pub depends_on: String,
    pub extensions_contract: String,
    pub program_signoff_contract: String,
}

pub fn cpf7_intel_field_signoff_fixture() -> Option<Cpf7IntelFieldSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7-intel-field-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf7_intel_verify_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf7-intel-field-signoff.mjs"
    ));
    const CHAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf7-intel-field-chain.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf7-intel-field-signoff-smoke.sh"
    ));
    SCRIPT.contains("verify-cpf6-intel-field-signoff.mjs")
        && SCRIPT.contains("verify-cpf7-extensions.mjs")
        && SCRIPT.contains("verify-cpf7r7-program-signoff.mjs")
        && SCRIPT.contains("shell_cpf7_intel_field_signoff_parity_status")
        && CHAIN.contains(CPF7_INTEL_FIELD_CHAIN_CONTRACT)
        && SMOKE.contains("verify-cpf7-intel-field-signoff.mjs")
}

fn cpf7_extensions_documented() -> bool {
    const OPS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/MAC_EXPLORER_OPERATIONS.md"
    ));
    const EXT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF7_EXTENSIONS_100.md"
    ));
    OPS.contains("verify-cpf7-extensions.mjs")
        && EXT.contains(crate::CPF7_EXTENSIONS_FIELD_100_SIGNOFF_CONTRACT)
}

pub fn cpf7_intel_field_signoff_status() -> Cpf7IntelFieldSignoffStatus {
    let fixture = cpf7_intel_field_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let depends_on = fixture
        .as_ref()
        .map(|f| f.depends_on.clone())
        .unwrap_or_else(|| crate::CPF6_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let extensions_contract = fixture
        .as_ref()
        .map(|f| f.extensions_contract.clone())
        .unwrap_or_else(|| "cpf7-extensions-v1".to_string());
    let program_signoff_contract = fixture
        .as_ref()
        .map(|f| f.program_signoff_contract.clone())
        .unwrap_or_else(|| crate::CPF7_EXTENSIONS_R6_PROGRAM_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf7IntelFieldSignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf6_dep = depends_on == crate::CPF6_INTEL_FIELD_SIGNOFF_CONTRACT;
    let cpf6_intel_field_signoff_ready = cpf6_dep && crate::cpf6_intel_field_signoff_ready();
    let ext_dep = extensions_contract == "cpf7-extensions-v1";
    let extensions_field_signoff_ready =
        (!ext_dep || crate::cpf7_extensions_ex6_field_100_ready()) && ext_dep;
    let cpf7_extensions_program_ready = cpf7_extensions_documented()
        && ext_dep
        && program_signoff_contract == crate::CPF7_EXTENSIONS_R6_PROGRAM_CONTRACT
        && crate::cpf7_extensions_r6_program_field_ready();
    let cpf7r7_program_ready = crate::cpf7r7_competitor_contract_ready();
    let program_parity_gate_ready =
        ready(|f| f.program_parity_gate) && cpf7_intel_verify_documented();
    let cpf7_intel_field_signoff_ready = program_parity_gate_ready
        && cpf6_intel_field_signoff_ready
        && extensions_field_signoff_ready
        && cpf7_extensions_program_ready
        && cpf7r7_program_ready;
    Cpf7IntelFieldSignoffStatus {
        contract,
        intel_field_program_chain_contract: CPF7_INTEL_FIELD_CHAIN_CONTRACT.to_string(),
        program_parity_gate_ready,
        cpf7_intel_field_signoff_ready,
        cpf6_intel_field_signoff_ready,
        extensions_field_signoff_ready,
        cpf7_extensions_program_ready,
        cpf7r7_program_ready,
        depends_on,
        extensions_contract,
        program_signoff_contract,
    }
}

pub fn cpf7_intel_field_signoff_ready() -> bool {
    let st = cpf7_intel_field_signoff_status();
    cpf7_intel_field_signoff_fixture()
        .is_some_and(|f| f.contract == CPF7_INTEL_FIELD_SIGNOFF_CONTRACT)
        && st.cpf7_intel_field_signoff_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7_intel_field_fixture_contract() {
        let f = cpf7_intel_field_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert_eq!(f.depends_on, "cpf6-intel-field-signoff-v1");
    }

    #[test]
    fn cpf7_intel_field_status_smoke() {
        let st = cpf7_intel_field_signoff_status();
        assert_eq!(st.contract, CPF7_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert!(st.program_parity_gate_ready);
    }
}
