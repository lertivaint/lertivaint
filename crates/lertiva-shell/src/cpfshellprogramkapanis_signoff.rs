//! CPF-SHELL-PROGRAM-KAPANIS — kabuk program stack master kapanışı (R-7 → chrome 4.7).

use serde::{Deserialize, Serialize};

pub const CPFSHELLPROGRAMKAPANIS_SIGNOFF_CONTRACT: &str = "cpfshellprogramkapanis-signoff-v1";
pub const CPF_SHELL_PROGRAM_KAPANIS_LAST_WAVE: &str =
    "0.0.125-cpfshellchromeprogramcomplete-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfShellProgramKapanisSignoffFixture {
    pub contract: String,
    pub cpf_shell_chrome_program: bool,
    pub shell_competitor_parity_kapanis: bool,
    pub ship_lock_program_stack: bool,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfShellProgramKapanisStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf_shell_chrome_program_ready: bool,
    pub shell_competitor_parity_kapanis_ready: bool,
    pub ship_lock_program_stack_ready: bool,
    pub cpf_shell_program_kapanis_ready: bool,
    pub cpf_shell_program_kapanis_last_wave: String,
}

pub fn cpfshellprogramkapanis_signoff_fixture() -> Option<CpfShellProgramKapanisSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpfshellprogramkapanis-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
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
    ]
    .iter()
    .all(|needle| SCRIPT.contains(needle))
}

fn shell_competitor_parity_kapanis_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SHELL_COMPETITOR_PARITY.md"
    ));
    DOC.contains("CPF-PROGRAM-R-7")
        && DOC.contains("CPF-C2-PROGRAM")
        && DOC.contains("CPF-SHELL-CHROME-PROGRAM")
        && DOC.contains("CPF-SHELL-PROGRAM-KAPANIS")
        && DOC.contains("verify-shell-chrome-program-complete")
}

pub fn cpfshellprogramkapanis_program_status() -> CpfShellProgramKapanisStatus {
    let fixture = cpfshellprogramkapanis_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPFSHELLPROGRAMKAPANIS_SIGNOFF_CONTRACT.to_string());
    let ready = |flag: fn(&CpfShellProgramKapanisSignoffFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };

    let cpf_shell_chrome_program_ready = ready(|f| f.cpf_shell_chrome_program)
        && crate::cpfshellchromeprogram_competitor_contract_ready();
    let shell_competitor_parity_kapanis_ready = ready(|f| f.shell_competitor_parity_kapanis)
        && shell_competitor_parity_kapanis_documented();
    let ship_lock_program_stack_ready =
        ready(|f| f.ship_lock_program_stack) && ship_lock_program_stack_documented();

    let program_parity_gate_ready = ready(|f| f.program_parity_gate)
        && cpf_shell_chrome_program_ready
        && shell_competitor_parity_kapanis_ready
        && ship_lock_program_stack_ready;

    let cpf_shell_program_kapanis_ready = program_parity_gate_ready;

    CpfShellProgramKapanisStatus {
        contract,
        program_parity_gate_ready,
        cpf_shell_chrome_program_ready,
        shell_competitor_parity_kapanis_ready,
        ship_lock_program_stack_ready,
        cpf_shell_program_kapanis_ready,
        cpf_shell_program_kapanis_last_wave: CPF_SHELL_PROGRAM_KAPANIS_LAST_WAVE.into(),
    }
}

pub fn cpfshellprogramkapanis_competitor_contract_ready() -> bool {
    let st = cpfshellprogramkapanis_program_status();
    cpfshellprogramkapanis_signoff_fixture()
        .is_some_and(|f| f.contract == CPFSHELLPROGRAMKAPANIS_SIGNOFF_CONTRACT)
        && st.cpf_shell_program_kapanis_ready
        && st.program_parity_gate_ready
        && st.cpf_shell_chrome_program_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpfshellprogramkapanis_fixture_parses() {
        let f = cpfshellprogramkapanis_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPFSHELLPROGRAMKAPANIS_SIGNOFF_CONTRACT);
        assert!(f.cpf_shell_chrome_program);
    }

    #[test]
    fn cpfshellprogramkapanis_program_gate() {
        crate::with_isolated_shell_test_env(|| {
            let st = cpfshellprogramkapanis_program_status();
            assert!(cpfshellprogramkapanis_competitor_contract_ready());
            assert!(st.cpf_shell_program_kapanis_ready);
            assert!(st.cpf_shell_chrome_program_ready);
            assert!(st.ship_lock_program_stack_ready);
        });
    }
}
