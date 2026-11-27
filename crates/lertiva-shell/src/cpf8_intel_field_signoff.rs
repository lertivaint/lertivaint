//! CPF-8 Intel günlük sürücü — CPF-7 Intel + DevTools + CPF8R-7.

use serde::{Deserialize, Serialize};

pub const CPF8_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf8-intel-field-signoff-v1";
pub const CPF8_INTEL_FIELD_CHAIN_CONTRACT: &str = "cpf8-intel-field-chain-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8IntelFieldSignoffFixture {
    pub contract: String,
    pub depends_on: String,
    pub devtools_contract: String,
    pub program_signoff_contract: String,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8IntelFieldSignoffStatus {
    pub contract: String,
    pub intel_field_program_chain_contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf8_intel_field_signoff_ready: bool,
    pub cpf7_intel_field_signoff_ready: bool,
    pub devtools_field_signoff_ready: bool,
    pub cpf8_devtools_program_ready: bool,
    pub cpf8r7_program_ready: bool,
    pub depends_on: String,
    pub devtools_contract: String,
    pub program_signoff_contract: String,
}

pub fn cpf8_intel_field_signoff_fixture() -> Option<Cpf8IntelFieldSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf8-intel-field-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf8_intel_verify_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf8-intel-field-signoff.mjs"
    ));
    const CHAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf8-intel-field-chain.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-intel-field-signoff-smoke.sh"
    ));
    SCRIPT.contains("verify-cpf7-intel-field-signoff.mjs")
        && SCRIPT.contains("verify-cpf8-devtools.mjs")
        && SCRIPT.contains("verify-cpf8r7-program-signoff.mjs")
        && SCRIPT.contains("shell_cpf8_intel_field_signoff_parity_status")
        && CHAIN.contains(CPF8_INTEL_FIELD_CHAIN_CONTRACT)
        && SMOKE.contains("verify-cpf8-intel-field-signoff.mjs")
}

fn cpf8_devtools_documented() -> bool {
    const OPS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/MAC_EXPLORER_OPERATIONS.md"
    ));
    const DT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_100.md"
    ));
    OPS.contains("verify-cpf8-devtools.mjs")
        && DT.contains(crate::CPF8_DEVTOOLS_FIELD_100_SIGNOFF_CONTRACT)
}

pub fn cpf8_intel_field_signoff_status() -> Cpf8IntelFieldSignoffStatus {
    let fixture = cpf8_intel_field_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF8_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let depends_on = fixture
        .as_ref()
        .map(|f| f.depends_on.clone())
        .unwrap_or_else(|| crate::CPF7_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let devtools_contract = fixture
        .as_ref()
        .map(|f| f.devtools_contract.clone())
        .unwrap_or_else(|| "cpf8-devtools-v1".to_string());
    let program_signoff_contract = fixture
        .as_ref()
        .map(|f| f.program_signoff_contract.clone())
        .unwrap_or_else(|| crate::CPF8_DEVTOOLS_R6_PROGRAM_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf8IntelFieldSignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf7_dep = depends_on == crate::CPF7_INTEL_FIELD_SIGNOFF_CONTRACT;
    let cpf7_intel_field_signoff_ready = cpf7_dep && crate::cpf7_intel_field_signoff_ready();
    let dt_dep = devtools_contract == "cpf8-devtools-v1";
    let devtools_field_signoff_ready =
        (!dt_dep || crate::cpf8_devtools_dt6_field_100_ready()) && dt_dep;
    let cpf8_devtools_program_ready = cpf8_devtools_documented()
        && dt_dep
        && program_signoff_contract == crate::CPF8_DEVTOOLS_R6_PROGRAM_CONTRACT
        && crate::cpf8_devtools_r6_program_field_ready();
    let cpf8r7_program_ready = crate::cpf8r7_competitor_contract_ready();
    let program_parity_gate_ready =
        ready(|f| f.program_parity_gate) && cpf8_intel_verify_documented();
    let cpf8_intel_field_signoff_ready = program_parity_gate_ready
        && cpf7_intel_field_signoff_ready
        && devtools_field_signoff_ready
        && cpf8_devtools_program_ready
        && cpf8r7_program_ready;
    Cpf8IntelFieldSignoffStatus {
        contract,
        intel_field_program_chain_contract: CPF8_INTEL_FIELD_CHAIN_CONTRACT.to_string(),
        program_parity_gate_ready,
        cpf8_intel_field_signoff_ready,
        cpf7_intel_field_signoff_ready,
        devtools_field_signoff_ready,
        cpf8_devtools_program_ready,
        cpf8r7_program_ready,
        depends_on,
        devtools_contract,
        program_signoff_contract,
    }
}

pub fn cpf8_intel_field_signoff_ready() -> bool {
    let st = cpf8_intel_field_signoff_status();
    cpf8_intel_field_signoff_fixture()
        .is_some_and(|f| f.contract == CPF8_INTEL_FIELD_SIGNOFF_CONTRACT)
        && st.cpf8_intel_field_signoff_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf8_intel_field_fixture_contract() {
        let f = cpf8_intel_field_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF8_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert_eq!(f.depends_on, "cpf7-intel-field-signoff-v1");
    }

    #[test]
    fn cpf8_intel_field_status_smoke() {
        let st = cpf8_intel_field_signoff_status();
        assert_eq!(st.contract, CPF8_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert!(st.program_parity_gate_ready);
    }
}
