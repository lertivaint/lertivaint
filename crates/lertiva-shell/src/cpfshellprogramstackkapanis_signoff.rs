//! CPF-SHELL-PROGRAM-STACK-KAPANIS — B2 kapanış + chrome program-complete master zinciri.

use serde::{Deserialize, Serialize};

pub const CPFSHELLPROGRAMSTACKKAPANIS_SIGNOFF_CONTRACT: &str =
    "cpfshellprogramstackkapanis-signoff-v1";
pub const CPF_SHELL_PROGRAM_STACK_KAPANIS_LAST_WAVE: &str =
    "0.0.129-cpfshellprogramstackkapanis-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfShellProgramStackKapanisSignoffFixture {
    pub contract: String,
    pub cpf_shell_b2_program_kapanis: bool,
    pub shell_chrome_program_complete: bool,
    pub ship_lock_program_stack: bool,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfShellProgramStackKapanisStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf_shell_b2_program_kapanis_ready: bool,
    pub shell_chrome_program_complete_ready: bool,
    pub ship_lock_program_stack_ready: bool,
    pub cpf_shell_program_stack_kapanis_ready: bool,
    pub cpf_shell_program_stack_kapanis_last_wave: String,
}

pub fn cpfshellprogramstackkapanis_signoff_fixture(
) -> Option<CpfShellProgramStackKapanisSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpfshellprogramstackkapanis-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn shell_chrome_program_complete_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-shell-chrome-program-complete.mjs"
    ));
    SCRIPT.contains("verify-shell-chrome-p50-merge.mjs")
        && SCRIPT.contains("verify-c2-shell-competitor.mjs")
}

fn shell_program_stack_parity_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SHELL_COMPETITOR_PARITY.md"
    ));
    DOC.contains("CPF-SHELL-PROGRAM-STACK-KAPANIS")
        && DOC.contains("verify-shell-chrome-program-complete.mjs")
        && DOC.contains("verify-cpfshellprogramstackkapanis-program-signoff.mjs")
        && DOC.contains("CPF-SHELL-B2-PROGRAM-KAPANIS")
}

fn ship_lock_program_stack_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/cpf0-ship-lock-verify.sh"
    ));
    [
        "verify-cpfprogramr7-program-signoff.mjs",
        "verify-cpfc2program-program-signoff.mjs",
        "verify-cpfshellchromeprogram-program-signoff.mjs",
        "verify-cpfshellprogramkapanis-program-signoff.mjs",
        "verify-cpfshellchromeprogramcomplete-program-signoff.mjs",
        "verify-cpfshellrealcompetitorprogram-program-signoff.mjs",
        "verify-cpfshellc2programkapanis-program-signoff.mjs",
        "verify-cpfshellb2programkapanis-program-signoff.mjs",
        "verify-shell-chrome-program-complete.mjs",
        "verify-cpfshellprogramstackkapanis-program-signoff.mjs",
    ]
    .iter()
    .all(|needle| SCRIPT.contains(needle))
}

pub fn cpfshellprogramstackkapanis_program_status() -> CpfShellProgramStackKapanisStatus {
    let fixture = cpfshellprogramstackkapanis_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPFSHELLPROGRAMSTACKKAPANIS_SIGNOFF_CONTRACT.to_string());
    let ready = |flag: fn(&CpfShellProgramStackKapanisSignoffFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };

    let cpf_shell_b2_program_kapanis_ready = ready(|f| f.cpf_shell_b2_program_kapanis)
        && crate::cpfshellb2programkapanis_competitor_contract_ready();
    let shell_chrome_program_complete_ready = ready(|f| f.shell_chrome_program_complete)
        && shell_chrome_program_complete_documented()
        && shell_program_stack_parity_documented();
    let ship_lock_program_stack_ready =
        ready(|f| f.ship_lock_program_stack) && ship_lock_program_stack_documented();

    let program_parity_gate_ready = ready(|f| f.program_parity_gate)
        && cpf_shell_b2_program_kapanis_ready
        && shell_chrome_program_complete_ready
        && ship_lock_program_stack_ready;

    let cpf_shell_program_stack_kapanis_ready = program_parity_gate_ready;

    CpfShellProgramStackKapanisStatus {
        contract,
        program_parity_gate_ready,
        cpf_shell_b2_program_kapanis_ready,
        shell_chrome_program_complete_ready,
        ship_lock_program_stack_ready,
        cpf_shell_program_stack_kapanis_ready,
        cpf_shell_program_stack_kapanis_last_wave: CPF_SHELL_PROGRAM_STACK_KAPANIS_LAST_WAVE.into(),
    }
}

pub fn cpfshellprogramstackkapanis_competitor_contract_ready() -> bool {
    let st = cpfshellprogramstackkapanis_program_status();
    cpfshellprogramstackkapanis_signoff_fixture()
        .is_some_and(|f| f.contract == CPFSHELLPROGRAMSTACKKAPANIS_SIGNOFF_CONTRACT)
        && st.cpf_shell_program_stack_kapanis_ready
        && st.program_parity_gate_ready
        && st.ship_lock_program_stack_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpfshellprogramstackkapanis_fixture_parses() {
        let f = cpfshellprogramstackkapanis_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPFSHELLPROGRAMSTACKKAPANIS_SIGNOFF_CONTRACT);
        assert!(f.shell_chrome_program_complete);
        assert!(f.ship_lock_program_stack);
    }

    #[test]
    fn cpfshellprogramstackkapanis_program_gate() {
        crate::with_isolated_shell_test_env(|| {
            let st = cpfshellprogramstackkapanis_program_status();
            assert!(cpfshellprogramstackkapanis_competitor_contract_ready());
            assert!(st.cpf_shell_program_stack_kapanis_ready);
            assert!(st.shell_chrome_program_complete_ready);
            assert!(st.ship_lock_program_stack_ready);
        });
    }
}
