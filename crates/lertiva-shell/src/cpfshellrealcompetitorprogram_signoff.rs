//! CPF-SHELL-REAL-COMPETITOR-PROGRAM — chrome program-complete + verify-real-competitor-ux R7 kapanışı.

use serde::{Deserialize, Serialize};

pub const CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT: &str =
    "cpfshellrealcompetitorprogram-signoff-v1";
pub const CPF_SHELL_REAL_COMPETITOR_PROGRAM_LAST_WAVE: &str =
    "0.0.126-cpfshellrealcompetitorprogram-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfShellRealCompetitorProgramSignoffFixture {
    pub contract: String,
    pub cpf_shell_chrome_program_complete: bool,
    pub verify_real_competitor_ux: bool,
    pub shell_program_stack_ship_lock: bool,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfShellRealCompetitorProgramStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf_shell_chrome_program_complete_ready: bool,
    pub verify_real_competitor_ux_ready: bool,
    pub shell_program_stack_ship_lock_ready: bool,
    pub cpf_shell_real_competitor_program_ready: bool,
    pub cpf_shell_real_competitor_program_last_wave: String,
}

pub fn cpfshellrealcompetitorprogram_signoff_fixture(
) -> Option<CpfShellRealCompetitorProgramSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpfshellrealcompetitorprogram-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn verify_real_competitor_ux_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-real-competitor-ux.mjs"
    ));
    SCRIPT.contains("R7 program master")
        && SCRIPT.contains("R7 shell program stack")
        && SCRIPT.contains("CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT")
        && SCRIPT.contains("cpfshellchromeprogramcomplete_program_gate")
}

fn shell_program_stack_ship_lock_documented() -> bool {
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
        "verify-real-competitor-ux.mjs",
    ]
    .iter()
    .all(|needle| SCRIPT.contains(needle))
}

fn shell_real_competitor_parity_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SHELL_COMPETITOR_PARITY.md"
    ));
    DOC.contains("CPF-SHELL-REAL-COMPETITOR-PROGRAM")
        && DOC.contains("verify-cpfshellrealcompetitorprogram-program-signoff.mjs")
        && DOC.contains("verify-real-competitor-ux.mjs")
}

pub fn cpfshellrealcompetitorprogram_program_status() -> CpfShellRealCompetitorProgramStatus {
    let fixture = cpfshellrealcompetitorprogram_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT.to_string());
    let ready = |flag: fn(&CpfShellRealCompetitorProgramSignoffFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };

    let cpf_shell_chrome_program_complete_ready = ready(|f| f.cpf_shell_chrome_program_complete)
        && crate::cpfshellchromeprogramcomplete_competitor_contract_ready();
    let verify_real_competitor_ux_ready = ready(|f| f.verify_real_competitor_ux)
        && verify_real_competitor_ux_documented()
        && shell_real_competitor_parity_documented();
    let shell_program_stack_ship_lock_ready =
        ready(|f| f.shell_program_stack_ship_lock) && shell_program_stack_ship_lock_documented();

    let program_parity_gate_ready = ready(|f| f.program_parity_gate)
        && cpf_shell_chrome_program_complete_ready
        && verify_real_competitor_ux_ready
        && shell_program_stack_ship_lock_ready;

    let cpf_shell_real_competitor_program_ready = program_parity_gate_ready;

    CpfShellRealCompetitorProgramStatus {
        contract,
        program_parity_gate_ready,
        cpf_shell_chrome_program_complete_ready,
        verify_real_competitor_ux_ready,
        shell_program_stack_ship_lock_ready,
        cpf_shell_real_competitor_program_ready,
        cpf_shell_real_competitor_program_last_wave: CPF_SHELL_REAL_COMPETITOR_PROGRAM_LAST_WAVE
            .into(),
    }
}

pub fn cpfshellrealcompetitorprogram_competitor_contract_ready() -> bool {
    let st = cpfshellrealcompetitorprogram_program_status();
    cpfshellrealcompetitorprogram_signoff_fixture()
        .is_some_and(|f| f.contract == CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT)
        && st.cpf_shell_real_competitor_program_ready
        && st.program_parity_gate_ready
        && st.cpf_shell_chrome_program_complete_ready
        && st.verify_real_competitor_ux_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpfshellrealcompetitorprogram_fixture_parses() {
        let f = cpfshellrealcompetitorprogram_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT);
        assert!(f.verify_real_competitor_ux);
        assert!(f.shell_program_stack_ship_lock);
    }

    #[test]
    fn cpfshellrealcompetitorprogram_program_gate() {
        crate::with_isolated_shell_test_env(|| {
            let st = cpfshellrealcompetitorprogram_program_status();
            assert!(cpfshellrealcompetitorprogram_competitor_contract_ready());
            assert!(st.cpf_shell_real_competitor_program_ready);
            assert!(st.verify_real_competitor_ux_ready);
            assert!(st.shell_program_stack_ship_lock_ready);
        });
    }
}
