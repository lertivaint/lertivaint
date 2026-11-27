//! CPF-6 Intel günlük sürücü — CPF-5 Intel + web-compat + CPF6R-7.

use serde::{Deserialize, Serialize};

pub const CPF6_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf6-intel-field-signoff-v1";
pub const CPF6_INTEL_FIELD_CHAIN_CONTRACT: &str = "cpf6-intel-field-chain-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6IntelFieldSignoffFixture {
    pub contract: String,
    pub depends_on: String,
    pub web_compat_contract: String,
    pub program_signoff_contract: String,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6IntelFieldSignoffStatus {
    pub contract: String,
    pub intel_field_program_chain_contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf6_intel_field_signoff_ready: bool,
    pub cpf5_intel_field_signoff_ready: bool,
    pub web_compat_field_signoff_ready: bool,
    pub cpf6_web_compat_program_ready: bool,
    pub cpf6r7_program_ready: bool,
    pub depends_on: String,
    pub web_compat_contract: String,
    pub program_signoff_contract: String,
}

pub fn cpf6_intel_field_signoff_fixture() -> Option<Cpf6IntelFieldSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6-intel-field-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf6_intel_verify_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf6-intel-field-signoff.mjs"
    ));
    const CHAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf6-intel-field-chain.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf6-intel-field-signoff-smoke.sh"
    ));
    SCRIPT.contains("verify-cpf5-intel-field-signoff.mjs")
        && SCRIPT.contains("verify-cpf6-web-compat.mjs")
        && SCRIPT.contains("verify-cpf6r7-program-signoff.mjs")
        && SCRIPT.contains("shell_cpf6_intel_field_signoff_parity_status")
        && CHAIN.contains(CPF6_INTEL_FIELD_CHAIN_CONTRACT)
        && SMOKE.contains("verify-cpf6-intel-field-signoff.mjs")
}

fn cpf6_web_compat_documented() -> bool {
    const OPS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/MAC_EXPLORER_OPERATIONS.md"
    ));
    const WC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF6_WEB_COMPAT_100.md"
    ));
    OPS.contains("verify-cpf6-web-compat.mjs")
        && WC.contains(crate::CPF6_WEB_COMPAT_FIELD_100_SIGNOFF_CONTRACT)
}

pub fn cpf6_intel_field_signoff_status() -> Cpf6IntelFieldSignoffStatus {
    let fixture = cpf6_intel_field_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let depends_on = fixture
        .as_ref()
        .map(|f| f.depends_on.clone())
        .unwrap_or_else(|| crate::CPF5_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let web_compat_contract = fixture
        .as_ref()
        .map(|f| f.web_compat_contract.clone())
        .unwrap_or_else(|| "cpf6-web-compat-v1".to_string());
    let program_signoff_contract = fixture
        .as_ref()
        .map(|f| f.program_signoff_contract.clone())
        .unwrap_or_else(|| crate::CPF6_WEB_COMPAT_R6_PROGRAM_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf6IntelFieldSignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf5_dep = depends_on == crate::CPF5_INTEL_FIELD_SIGNOFF_CONTRACT;
    let cpf5_intel_field_signoff_ready = cpf5_dep && crate::cpf5_intel_field_signoff_ready();
    let wc_dep = web_compat_contract == "cpf6-web-compat-v1";
    let web_compat_field_signoff_ready =
        (!wc_dep || crate::cpf6_web_compat_wc6_field_100_ready()) && wc_dep;
    let cpf6_web_compat_program_ready = cpf6_web_compat_documented()
        && wc_dep
        && program_signoff_contract == crate::CPF6_WEB_COMPAT_R6_PROGRAM_CONTRACT
        && crate::cpf6_web_compat_r6_program_field_ready();
    let cpf6r7_program_ready = crate::cpf6r7_competitor_contract_ready();
    let program_parity_gate_ready =
        ready(|f| f.program_parity_gate) && cpf6_intel_verify_documented();
    let cpf6_intel_field_signoff_ready = program_parity_gate_ready
        && cpf5_intel_field_signoff_ready
        && web_compat_field_signoff_ready
        && cpf6_web_compat_program_ready
        && cpf6r7_program_ready;
    Cpf6IntelFieldSignoffStatus {
        contract,
        intel_field_program_chain_contract: CPF6_INTEL_FIELD_CHAIN_CONTRACT.to_string(),
        program_parity_gate_ready,
        cpf6_intel_field_signoff_ready,
        cpf5_intel_field_signoff_ready,
        web_compat_field_signoff_ready,
        cpf6_web_compat_program_ready,
        cpf6r7_program_ready,
        depends_on,
        web_compat_contract,
        program_signoff_contract,
    }
}

pub fn cpf6_intel_field_signoff_ready() -> bool {
    let st = cpf6_intel_field_signoff_status();
    cpf6_intel_field_signoff_fixture()
        .is_some_and(|f| f.contract == CPF6_INTEL_FIELD_SIGNOFF_CONTRACT)
        && st.cpf6_intel_field_signoff_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6_intel_field_fixture_contract() {
        let f = cpf6_intel_field_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert_eq!(f.depends_on, "cpf5-intel-field-signoff-v1");
    }

    #[test]
    fn cpf6_intel_field_status_smoke() {
        let st = cpf6_intel_field_signoff_status();
        assert_eq!(st.contract, CPF6_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert!(st.program_parity_gate_ready);
    }
}
