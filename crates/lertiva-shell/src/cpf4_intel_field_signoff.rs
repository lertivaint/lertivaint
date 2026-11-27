//! CPF-4 Intel günlük sürücü — CPF-3 saha + kabuk R-7 + Intel saha suite.

use serde::{Deserialize, Serialize};

pub const CPF4_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf4-intel-field-signoff-v1";
pub const CPF4_INTEL_FIELD_CHAIN_CONTRACT: &str = "cpf4-intel-field-chain-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4IntelFieldSignoffFixture {
    pub contract: String,
    pub depends_on: String,
    pub intel_field_saha_suite_contract: String,
    pub daily_rubric_min_percent: u8,
    pub program_signoff_contract: String,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4IntelFieldSignoffStatus {
    pub contract: String,
    pub intel_field_program_chain_contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf4_intel_field_signoff_ready: bool,
    pub cpf3_field_signoff_ready: bool,
    pub cpf4_shell_parity_ready: bool,
    pub cpf4r7_program_ready: bool,
    pub intel_field_saha_suite_ready: bool,
    pub daily_rubric_ready: bool,
    pub depends_on: String,
    pub program_signoff_contract: String,
    pub daily_rubric_min_percent: u8,
}

pub fn cpf4_intel_field_signoff_fixture() -> Option<Cpf4IntelFieldSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4-intel-field-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf4_intel_verify_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf4-intel-field-signoff.mjs"
    ));
    const CHAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf4-intel-field-chain.mjs"
    ));
    const SMOKE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf4-intel-field-signoff-smoke.sh"
    ));
    SCRIPT.contains("verify-cpf3-field-100-signoff.mjs")
        && SCRIPT.contains("verify-cpf4-shell-parity.mjs")
        && SCRIPT.contains("verify-cpf4r7-program-signoff.mjs")
        && SCRIPT.contains("shell_cpf4_intel_field_signoff_parity_status")
        && CHAIN.contains(CPF4_INTEL_FIELD_CHAIN_CONTRACT)
        && SMOKE.contains("verify-cpf4-intel-field-signoff.mjs")
}

fn cpf3_field_signoff_documented() -> bool {
    const OPS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/MAC_EXPLORER_OPERATIONS.md"
    ));
    OPS.contains("verify-cpf3-field-100-signoff.mjs")
        && OPS.contains("cpf3-fluidity-field-100-signoff-v1")
}

fn cpf4_shell_parity_documented() -> bool {
    const OPS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/MAC_EXPLORER_OPERATIONS.md"
    ));
    OPS.contains("verify-cpf4-shell-parity.mjs")
}

fn daily_rubric_documented(min_percent: u8) -> bool {
    const CHECKLIST: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SHELL_DAILY_DRIVER_CHECKLIST.md"
    ));
    CHECKLIST.contains(&format!("{min_percent}"))
        || CHECKLIST.contains(&format!("≥{min_percent}"))
        || CHECKLIST.contains(&format!(">={min_percent}"))
}

pub fn cpf4_intel_field_signoff_status() -> Cpf4IntelFieldSignoffStatus {
    let fixture = cpf4_intel_field_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF4_INTEL_FIELD_SIGNOFF_CONTRACT.to_string());
    let depends_on = fixture
        .as_ref()
        .map(|f| f.depends_on.clone())
        .unwrap_or_else(|| "cpf3-fluidity-field-100-signoff-v1".to_string());
    let program_signoff_contract = fixture
        .as_ref()
        .map(|f| f.program_signoff_contract.clone())
        .unwrap_or_else(|| crate::CPF4R7_SIGNOFF_CONTRACT.to_string());
    let daily_rubric_min_percent = fixture
        .as_ref()
        .map(|f| f.daily_rubric_min_percent)
        .unwrap_or(74);
    let ready =
        |flag: fn(&Cpf4IntelFieldSignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf3_dep = depends_on == "cpf3-fluidity-field-100-signoff-v1";
    let cpf3_field_signoff_ready = cpf3_dep && cpf3_field_signoff_documented();
    let cpf4_shell_parity_ready = cpf4_shell_parity_documented();
    let cpf4r7_program_ready = program_signoff_contract == crate::CPF4R7_SIGNOFF_CONTRACT
        && crate::cpf4r7_competitor_contract_ready();
    let saha_dep = fixture.as_ref().is_some_and(|f| {
        f.intel_field_saha_suite_contract == crate::INTEL_FIELD_SAHA_SUITE_CONTRACT
    });
    let intel_field_saha_suite_ready = if saha_dep {
        crate::intel_field_saha_suite_ready()
    } else {
        true
    };
    let daily_rubric_ready = daily_rubric_documented(daily_rubric_min_percent);
    let program_parity_gate_ready =
        ready(|f| f.program_parity_gate) && cpf4_intel_verify_documented();
    let cpf4_intel_field_signoff_ready = program_parity_gate_ready
        && cpf3_field_signoff_ready
        && cpf4_shell_parity_ready
        && cpf4r7_program_ready
        && intel_field_saha_suite_ready
        && daily_rubric_ready;
    Cpf4IntelFieldSignoffStatus {
        contract,
        intel_field_program_chain_contract: CPF4_INTEL_FIELD_CHAIN_CONTRACT.to_string(),
        program_parity_gate_ready,
        cpf4_intel_field_signoff_ready,
        cpf3_field_signoff_ready,
        cpf4_shell_parity_ready,
        cpf4r7_program_ready,
        intel_field_saha_suite_ready,
        daily_rubric_ready,
        depends_on,
        program_signoff_contract,
        daily_rubric_min_percent,
    }
}

pub fn cpf4_intel_field_signoff_ready() -> bool {
    let st = cpf4_intel_field_signoff_status();
    cpf4_intel_field_signoff_fixture()
        .is_some_and(|f| f.contract == CPF4_INTEL_FIELD_SIGNOFF_CONTRACT)
        && st.cpf4_intel_field_signoff_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf4_intel_field_fixture_contract() {
        let f = cpf4_intel_field_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF4_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert_eq!(f.depends_on, "cpf3-fluidity-field-100-signoff-v1");
    }

    #[test]
    fn cpf4_intel_field_status_smoke() {
        let st = cpf4_intel_field_signoff_status();
        assert_eq!(st.contract, CPF4_INTEL_FIELD_SIGNOFF_CONTRACT);
        assert!(st.program_parity_gate_ready);
    }
}
