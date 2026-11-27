//! Shell Intel saha programı — CPF Intel saha + kabuk C2→B2 stack.

use serde::{Deserialize, Serialize};

pub const SHELL_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT: &str = "shell-intel-field-program-signoff-v1";
pub const SHELL_INTEL_FIELD_PROGRAM_CHAIN_CONTRACT: &str = "shell-intel-field-program-chain-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellIntelFieldProgramSignoffFixture {
    pub contract: String,
    pub depends_on: String,
    pub terminal_shell_contract: String,
    pub program_parity_gate: bool,
    pub shell_program_stack: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellIntelFieldProgramSignoffStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub shell_intel_field_program_ready: bool,
    pub cpf_intel_field_program_ready: bool,
    pub cpf_shell_b2_program_kapanis_ready: bool,
    pub shell_program_stack_ready: bool,
    pub cpf_intel_field_program_contract: String,
    pub terminal_shell_contract: String,
    pub shell_intel_field_program_chain_contract: String,
}

pub fn shell_intel_field_program_signoff_fixture() -> Option<ShellIntelFieldProgramSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/shell-intel-field-program-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

const SHELL_PROGRAM_STACK: &[&str] = &[
    "verify-cpfc2program-program-signoff.mjs",
    "verify-cpfshellchromeprogram-program-signoff.mjs",
    "verify-cpfshellprogramkapanis-program-signoff.mjs",
    "verify-cpfshellchromeprogramcomplete-program-signoff.mjs",
    "verify-cpfshellrealcompetitorprogram-program-signoff.mjs",
    "verify-real-competitor-ux.mjs",
    "verify-c2-shell-competitor.mjs",
    "verify-cpfshellc2programkapanis-program-signoff.mjs",
    "verify-b2-shell-e2e.mjs",
    "verify-cpfshellb2programkapanis-program-signoff.mjs",
];

fn shell_program_stack_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-shell-intel-field-program-signoff.mjs"
    ));
    SHELL_PROGRAM_STACK.iter().all(|s| SCRIPT.contains(s))
        && SCRIPT.contains("verify-cpf-intel-field-program-signoff.mjs")
}

fn shell_intel_program_chain_documented() -> bool {
    const CHAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-shell-intel-field-program-chain.mjs"
    ));
    const SHIP: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/cpf0-ship-lock-verify.sh"
    ));
    CHAIN.contains(SHELL_INTEL_FIELD_PROGRAM_CHAIN_CONTRACT)
        && CHAIN.contains("verify-shell-intel-field-program-signoff.mjs")
        && SHIP.contains("verify-shell-intel-field-program-chain.mjs")
}

pub fn shell_intel_field_program_signoff_status() -> ShellIntelFieldProgramSignoffStatus {
    let fixture = shell_intel_field_program_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| SHELL_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT.to_string());
    let terminal_shell_contract = fixture
        .as_ref()
        .map(|f| f.terminal_shell_contract.clone())
        .unwrap_or_else(|| crate::CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT.to_string());
    let ready = |flag: fn(&ShellIntelFieldProgramSignoffFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    let cpf_intel_dep = fixture
        .as_ref()
        .is_some_and(|f| f.depends_on == crate::CPF_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT);
    let cpf_intel_field_program_ready =
        cpf_intel_dep && crate::cpf_intel_field_program_signoff_ready();
    let shell_program_stack_ready =
        ready(|f| f.shell_program_stack) && shell_program_stack_documented();
    let cpf_shell_b2_program_kapanis_ready = terminal_shell_contract
        == crate::CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT
        && crate::cpfshellb2programkapanis_competitor_contract_ready();
    let program_parity_gate_ready =
        ready(|f| f.program_parity_gate) && shell_intel_program_chain_documented();
    let shell_intel_field_program_ready = program_parity_gate_ready
        && cpf_intel_field_program_ready
        && shell_program_stack_ready
        && cpf_shell_b2_program_kapanis_ready;
    ShellIntelFieldProgramSignoffStatus {
        contract,
        program_parity_gate_ready,
        shell_intel_field_program_ready,
        cpf_intel_field_program_ready,
        cpf_shell_b2_program_kapanis_ready,
        shell_program_stack_ready,
        cpf_intel_field_program_contract: crate::CPF_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT
            .to_string(),
        terminal_shell_contract,
        shell_intel_field_program_chain_contract: SHELL_INTEL_FIELD_PROGRAM_CHAIN_CONTRACT
            .to_string(),
    }
}

pub fn shell_intel_field_program_signoff_ready() -> bool {
    let st = shell_intel_field_program_signoff_status();
    shell_intel_field_program_signoff_fixture()
        .is_some_and(|f| f.contract == SHELL_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT)
        && st.shell_intel_field_program_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_intel_field_program_fixture_parses() {
        let f = shell_intel_field_program_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, SHELL_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT);
        assert_eq!(
            f.depends_on,
            crate::CPF_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT
        );
    }

    #[test]
    fn shell_intel_field_program_gate() {
        assert!(shell_intel_field_program_signoff_ready());
    }
}
