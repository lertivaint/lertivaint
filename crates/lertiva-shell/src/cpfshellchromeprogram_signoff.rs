//! CPF-SHELL-CHROME-PROGRAM — CPF-C2 + P40–P50 chrome program kapanışı (CPF-4.7).

use serde::{Deserialize, Serialize};

pub const CPFSHELLCHROMEPROGRAM_SIGNOFF_CONTRACT: &str = "cpfshellchromeprogram-signoff-v1";
pub const CPF_SHELL_CHROME_PROGRAM_LAST_WAVE: &str =
    "0.0.125-cpfshellchromeprogramcomplete-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfShellChromeProgramSignoffFixture {
    pub contract: String,
    pub cpf_c2_program: bool,
    pub shell_chrome_program_complete: bool,
    pub chrome_p50_merge_surface: bool,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfShellChromeProgramStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf_c2_program_ready: bool,
    pub shell_chrome_program_complete_ready: bool,
    pub chrome_p50_merge_ready: bool,
    pub cpf_shell_chrome_program_ready: bool,
    pub cpf_shell_chrome_program_last_wave: String,
}

pub fn cpfshellchromeprogram_signoff_fixture() -> Option<CpfShellChromeProgramSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpfshellchromeprogram-signoff-fixture.json"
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

fn chrome_p50_merge_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SHELL_CHROME_P50_MERGE.md"
    ));
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-shell-chrome-p50-merge.mjs"
    ));
    DOC.contains("verify-shell-chrome-program-complete.mjs")
        && SCRIPT.contains("verify-shell-chrome-p50-s206.mjs")
}

pub fn cpfshellchromeprogram_program_status() -> CpfShellChromeProgramStatus {
    let fixture = cpfshellchromeprogram_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPFSHELLCHROMEPROGRAM_SIGNOFF_CONTRACT.to_string());
    let ready =
        |flag: fn(&CpfShellChromeProgramSignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);

    let cpf_c2_program_ready =
        ready(|f| f.cpf_c2_program) && crate::cpfc2program_competitor_contract_ready();
    let shell_chrome_program_complete_ready =
        ready(|f| f.shell_chrome_program_complete) && shell_chrome_program_complete_documented();
    let chrome_p50_merge_ready =
        ready(|f| f.chrome_p50_merge_surface) && chrome_p50_merge_documented();

    let program_parity_gate_ready = ready(|f| f.program_parity_gate)
        && cpf_c2_program_ready
        && shell_chrome_program_complete_ready
        && chrome_p50_merge_ready;

    let cpf_shell_chrome_program_ready = program_parity_gate_ready;

    CpfShellChromeProgramStatus {
        contract,
        program_parity_gate_ready,
        cpf_c2_program_ready,
        shell_chrome_program_complete_ready,
        chrome_p50_merge_ready,
        cpf_shell_chrome_program_ready,
        cpf_shell_chrome_program_last_wave: CPF_SHELL_CHROME_PROGRAM_LAST_WAVE.into(),
    }
}

pub fn cpfshellchromeprogram_competitor_contract_ready() -> bool {
    let st = cpfshellchromeprogram_program_status();
    cpfshellchromeprogram_signoff_fixture()
        .is_some_and(|f| f.contract == CPFSHELLCHROMEPROGRAM_SIGNOFF_CONTRACT)
        && st.cpf_shell_chrome_program_ready
        && st.program_parity_gate_ready
        && st.cpf_c2_program_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpfshellchromeprogram_fixture_parses() {
        let f = cpfshellchromeprogram_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPFSHELLCHROMEPROGRAM_SIGNOFF_CONTRACT);
        assert!(f.cpf_c2_program);
        assert!(f.shell_chrome_program_complete);
    }

    #[test]
    fn cpfshellchromeprogram_program_gate() {
        crate::with_isolated_shell_test_env(|| {
            let st = cpfshellchromeprogram_program_status();
            assert!(cpfshellchromeprogram_competitor_contract_ready());
            assert!(st.cpf_shell_chrome_program_ready);
            assert!(st.cpf_c2_program_ready);
            assert!(st.shell_chrome_program_complete_ready);
        });
    }
}
