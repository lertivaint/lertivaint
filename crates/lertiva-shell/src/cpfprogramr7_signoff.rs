//! CPF-PROGRAM-R-7 — CPF-4…12 program R-7 katmanlarının master kapanışı.

use serde::{Deserialize, Serialize};

pub const CPFPROGRAMR7_SIGNOFF_CONTRACT: &str = "cpfprogramr7-signoff-v1";
pub const CPF_PROGRAM_R7_TARGETS: usize = 9;
pub const CPF_PROGRAM_R7_LAST_WAVE: &str = "0.0.128-cpfshellb2programkapanis-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfProgramR7SignoffFixture {
    pub contract: String,
    pub aggregates_cpf4_through_cpf12: bool,
    pub program_parity_gate: bool,
    pub ship_lock_surface: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfProgramR7Status {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub aggregates_cpf4_through_cpf12_ready: bool,
    pub cpf4r_program_ready: bool,
    pub cpf5r_program_ready: bool,
    pub cpf6r_program_ready: bool,
    pub cpf7r_program_ready: bool,
    pub cpf8r_program_ready: bool,
    pub cpf9r_program_ready: bool,
    pub cpf10r_program_ready: bool,
    pub cpf11r_program_ready: bool,
    pub cpf12r_program_ready: bool,
    pub cpf_program_r7_ready: bool,
    pub cpf_program_r7_target_count: usize,
    pub cpf_program_r7_last_wave: String,
}

pub fn cpfprogramr7_signoff_fixture() -> Option<CpfProgramR7SignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpfprogramr7-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn ship_lock_r7_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/cpf0-ship-lock-verify.sh"
    ));
    [
        "verify-cpf4r7-program-signoff.mjs",
        "verify-cpf5r7-program-signoff.mjs",
        "verify-cpf6r7-program-signoff.mjs",
        "verify-cpf7r7-program-signoff.mjs",
        "verify-cpf8r7-program-signoff.mjs",
        "verify-cpf9r7-program-signoff.mjs",
        "verify-cpf10r7-program-signoff.mjs",
        "verify-cpf11r7-program-signoff.mjs",
        "verify-cpf12r7-program-signoff.mjs",
    ]
    .iter()
    .all(|needle| SCRIPT.contains(needle))
}

fn shell_chrome_program_complete_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-shell-chrome-program-complete.mjs"
    ));
    SCRIPT.contains("verify-shell-chrome-p50-merge.mjs")
        && SCRIPT.contains("verify-cpf2-cpf3-tab-sync-bridge.mjs")
        && SCRIPT.contains("verify-c2-shell-competitor.mjs")
}

fn intel_field_program_documented() -> bool {
    const OPS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/MAC_EXPLORER_OPERATIONS.md"
    ));
    const SHIP: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/cpf0-ship-lock-verify.sh"
    ));
    OPS.contains("verify-cpf-intel-field-program-signoff.mjs")
        && OPS.contains("verify-cpf12-intel-field-signoff.mjs")
        && OPS.contains("verify-cpf-consumer-surface-program.mjs")
        && SHIP.contains("verify-cpf-intel-field-program-chain.mjs")
}

pub fn cpfprogramr7_program_status() -> CpfProgramR7Status {
    let fixture = cpfprogramr7_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPFPROGRAMR7_SIGNOFF_CONTRACT.to_string());
    let gate_on =
        |flag: fn(&CpfProgramR7SignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);

    let aggregate_gate = gate_on(|f| f.aggregates_cpf4_through_cpf12);
    let cpf4r_program_ready = aggregate_gate && crate::cpf4r7_competitor_contract_ready();
    let cpf5r_program_ready = aggregate_gate && crate::cpf5r7_competitor_contract_ready();
    let cpf6r_program_ready = aggregate_gate && crate::cpf6r7_competitor_contract_ready();
    let cpf7r_program_ready = aggregate_gate && crate::cpf7r7_competitor_contract_ready();
    let cpf8r_program_ready = aggregate_gate && crate::cpf8r7_competitor_contract_ready();
    let cpf9r_program_ready = aggregate_gate && crate::cpf9r7_competitor_contract_ready();
    let cpf10r_program_ready = aggregate_gate && crate::cpf10r7_competitor_contract_ready();
    let cpf11r_program_ready = aggregate_gate && crate::cpf11r7_competitor_contract_ready();
    let cpf12r_program_ready = aggregate_gate && crate::cpf12r7_competitor_contract_ready();

    let aggregates_cpf4_through_cpf12_ready = gate_on(|f| f.aggregates_cpf4_through_cpf12)
        && cpf4r_program_ready
        && cpf5r_program_ready
        && cpf6r_program_ready
        && cpf7r_program_ready
        && cpf8r_program_ready
        && cpf9r_program_ready
        && cpf10r_program_ready
        && cpf11r_program_ready
        && cpf12r_program_ready
        && CPF_PROGRAM_R7_TARGETS == 9;

    let program_parity_gate_ready = gate_on(|f| f.program_parity_gate)
        && gate_on(|f| f.ship_lock_surface)
        && ship_lock_r7_documented()
        && shell_chrome_program_complete_documented()
        && intel_field_program_documented();

    let cpf_program_r7_ready = aggregates_cpf4_through_cpf12_ready && program_parity_gate_ready;

    CpfProgramR7Status {
        contract,
        program_parity_gate_ready,
        aggregates_cpf4_through_cpf12_ready,
        cpf4r_program_ready,
        cpf5r_program_ready,
        cpf6r_program_ready,
        cpf7r_program_ready,
        cpf8r_program_ready,
        cpf9r_program_ready,
        cpf10r_program_ready,
        cpf11r_program_ready,
        cpf12r_program_ready,
        cpf_program_r7_ready,
        cpf_program_r7_target_count: CPF_PROGRAM_R7_TARGETS,
        cpf_program_r7_last_wave: CPF_PROGRAM_R7_LAST_WAVE.into(),
    }
}

pub fn cpfprogramr7_competitor_contract_ready() -> bool {
    let st = cpfprogramr7_program_status();
    cpfprogramr7_signoff_fixture().is_some_and(|f| f.contract == CPFPROGRAMR7_SIGNOFF_CONTRACT)
        && st.cpf_program_r7_ready
        && st.program_parity_gate_ready
        && st.aggregates_cpf4_through_cpf12_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpfprogramr7_fixture_parses() {
        let f = cpfprogramr7_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPFPROGRAMR7_SIGNOFF_CONTRACT);
        assert!(f.aggregates_cpf4_through_cpf12);
        assert!(f.ship_lock_surface);
    }

    #[test]
    fn cpfprogramr7_program_gate() {
        crate::with_isolated_shell_test_env(|| {
            let st = cpfprogramr7_program_status();
            assert_eq!(st.cpf_program_r7_target_count, 9);
            assert!(cpfprogramr7_competitor_contract_ready());
            assert!(st.cpf_program_r7_ready);
            assert!(st.cpf4r_program_ready);
            assert!(st.cpf12r_program_ready);
        });
    }
}
