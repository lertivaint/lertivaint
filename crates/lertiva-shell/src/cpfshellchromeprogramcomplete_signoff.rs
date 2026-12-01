//! CPF-SHELL-CHROME-PROGRAM-COMPLETE — kapanış üstü `verify-shell-chrome-program-complete` kapısı.

use serde::{Deserialize, Serialize};

pub const CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT: &str =
    "cpfshellchromeprogramcomplete-signoff-v1";
pub const CPF_SHELL_CHROME_PROGRAM_COMPLETE_LAST_WAVE: &str =
    "0.0.128-cpfshellb2programkapanis-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfShellChromeProgramCompleteSignoffFixture {
    pub contract: String,
    pub cpf_shell_program_kapanis: bool,
    pub shell_chrome_program_complete: bool,
    pub verify_shell_chrome_program_complete: bool,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfShellChromeProgramCompleteStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf_shell_program_kapanis_ready: bool,
    pub shell_chrome_program_complete_ready: bool,
    pub verify_shell_chrome_program_complete_ready: bool,
    pub cpf_shell_chrome_program_complete_ready: bool,
    pub cpf_shell_chrome_program_complete_last_wave: String,
}

pub fn cpfshellchromeprogramcomplete_signoff_fixture(
) -> Option<CpfShellChromeProgramCompleteSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpfshellchromeprogramcomplete-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn verify_shell_chrome_program_complete_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-shell-chrome-program-complete.mjs"
    ));
    SCRIPT.contains("verify-shell-chrome-p50-merge.mjs")
        && SCRIPT.contains("verify-cpf4-shell-chrome-100-wave14.mjs")
        && SCRIPT.contains("verify-cpf2-cpf3-tab-sync-bridge.mjs")
        && SCRIPT.contains("verify-c2-shell-competitor.mjs")
}

fn verify_shell_chrome_program_repo_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-shell-chrome-program-repo.mjs"
    ));
    SCRIPT.contains("verify-shell-chrome-p50-merge.mjs")
        && SCRIPT.contains("verify-cpf2-cpf3-tab-sync-bridge.mjs")
        && SCRIPT.contains("verify-c2-shell-competitor.mjs")
        && !SCRIPT.contains("verify-cpf4-shell-chrome-100-wave14.mjs")
}

fn chrome_100_real_program_gate_ready() -> bool {
    crate::cpf4_shell_chrome_100_real_program_ready()
}

fn shell_chrome_program_complete_parity_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SHELL_COMPETITOR_PARITY.md"
    ));
    DOC.contains("CPF-SHELL-CHROME-PROGRAM-COMPLETE")
        && DOC.contains("verify-cpfshellchromeprogramcomplete-program-signoff.mjs")
        && DOC.contains("verify-shell-chrome-program-complete.mjs")
}

fn ship_lock_program_complete_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/cpf0-ship-lock-verify.sh"
    ));
    SCRIPT.contains("verify-cpfshellchromeprogramcomplete-program-signoff.mjs")
}

pub fn cpfshellchromeprogramcomplete_program_status() -> CpfShellChromeProgramCompleteStatus {
    let fixture = cpfshellchromeprogramcomplete_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT.to_string());
    let ready = |flag: fn(&CpfShellChromeProgramCompleteSignoffFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };

    let cpf_shell_program_kapanis_ready = ready(|f| f.cpf_shell_program_kapanis)
        && crate::cpfshellprogramkapanis_competitor_contract_ready();
    let shell_chrome_program_complete_ready = ready(|f| f.shell_chrome_program_complete)
        && crate::cpfshellchromeprogram_program_status().shell_chrome_program_complete_ready;
    let verify_shell_chrome_program_complete_ready =
        ready(|f| f.verify_shell_chrome_program_complete)
            && verify_shell_chrome_program_complete_script_ready()
            && verify_shell_chrome_program_repo_script_ready()
            && shell_chrome_program_complete_parity_documented()
            && ship_lock_program_complete_documented()
            && chrome_100_real_program_gate_ready();

    let program_parity_gate_ready = ready(|f| f.program_parity_gate)
        && cpf_shell_program_kapanis_ready
        && shell_chrome_program_complete_ready
        && verify_shell_chrome_program_complete_ready;

    let cpf_shell_chrome_program_complete_ready = program_parity_gate_ready;

    CpfShellChromeProgramCompleteStatus {
        contract,
        program_parity_gate_ready,
        cpf_shell_program_kapanis_ready,
        shell_chrome_program_complete_ready,
        verify_shell_chrome_program_complete_ready,
        cpf_shell_chrome_program_complete_ready,
        cpf_shell_chrome_program_complete_last_wave: CPF_SHELL_CHROME_PROGRAM_COMPLETE_LAST_WAVE
            .into(),
    }
}

pub fn cpfshellchromeprogramcomplete_competitor_contract_ready() -> bool {
    let st = cpfshellchromeprogramcomplete_program_status();
    cpfshellchromeprogramcomplete_signoff_fixture()
        .is_some_and(|f| f.contract == CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT)
        && st.cpf_shell_chrome_program_complete_ready
        && st.program_parity_gate_ready
        && st.cpf_shell_program_kapanis_ready
        && st.verify_shell_chrome_program_complete_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpfshellchromeprogramcomplete_fixture_parses() {
        let f = cpfshellchromeprogramcomplete_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT);
        assert!(f.cpf_shell_program_kapanis);
        assert!(f.verify_shell_chrome_program_complete);
    }

    #[test]
    fn cpfshellchromeprogramcomplete_program_gate() {
        crate::with_isolated_shell_test_env(|| {
            let st = cpfshellchromeprogramcomplete_program_status();
            assert!(cpfshellchromeprogramcomplete_competitor_contract_ready());
            assert!(st.cpf_shell_chrome_program_complete_ready);
            assert!(st.cpf_shell_program_kapanis_ready);
            assert!(st.verify_shell_chrome_program_complete_ready);
        });
    }
}
