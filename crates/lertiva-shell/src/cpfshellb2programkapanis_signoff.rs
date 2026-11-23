//! CPF-SHELL-B2-PROGRAM-KAPANIS — C2 program kapanışı + B2 günlük sürücü e2e kapısı.

use serde::{Deserialize, Serialize};

pub const CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT: &str = "cpfshellb2programkapanis-signoff-v1";
pub const CPF_SHELL_B2_PROGRAM_KAPANIS_LAST_WAVE: &str =
    "0.0.128-cpfshellb2programkapanis-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfShellB2ProgramKapanisSignoffFixture {
    pub contract: String,
    pub cpf_shell_c2_program_kapanis: bool,
    pub b2_shell_e2e: bool,
    pub competitor_ux_plan_kapanis: bool,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfShellB2ProgramKapanisStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf_shell_c2_program_kapanis_ready: bool,
    pub b2_shell_e2e_ready: bool,
    pub competitor_ux_plan_kapanis_ready: bool,
    pub cpf_shell_b2_program_kapanis_ready: bool,
    pub cpf_shell_b2_program_kapanis_last_wave: String,
}

pub fn cpfshellb2programkapanis_signoff_fixture() -> Option<CpfShellB2ProgramKapanisSignoffFixture>
{
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpfshellb2programkapanis-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn b2_shell_e2e_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-b2-shell-e2e.mjs"
    ));
    SCRIPT.contains("SHELL_PRODUCT_100") && SCRIPT.contains("cargo test -p lertiva-shell b2_")
}

fn competitor_ux_plan_kapanis_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/COMPETITOR_UX_100_PHASED_PLAN.md"
    ));
    DOC.contains("verify-c2-shell-competitor.mjs")
        && DOC.contains("verify-b2-shell-e2e.mjs")
        && DOC.contains("verify-real-competitor-ux.mjs")
}

fn shell_b2_program_kapanis_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SHELL_COMPETITOR_PARITY.md"
    ));
    DOC.contains("CPF-SHELL-B2-PROGRAM-KAPANIS")
        && DOC.contains("verify-b2-shell-e2e.mjs")
        && DOC.contains("verify-cpfshellb2programkapanis-program-signoff.mjs")
        && DOC.contains("verify-shell-intel-field-program-signoff.mjs")
}

fn shell_b2_program_kapanis_ship_lock_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/cpf0-ship-lock-verify.sh"
    ));
    [
        "verify-cpfshellc2programkapanis-program-signoff.mjs",
        "verify-b2-shell-e2e.mjs",
        "verify-cpfshellb2programkapanis-program-signoff.mjs",
        "verify-shell-intel-field-program-chain.mjs",
    ]
    .iter()
    .all(|needle| SCRIPT.contains(needle))
}

pub fn cpfshellb2programkapanis_program_status() -> CpfShellB2ProgramKapanisStatus {
    let fixture = cpfshellb2programkapanis_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT.to_string());
    let ready = |flag: fn(&CpfShellB2ProgramKapanisSignoffFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };

    let cpf_shell_c2_program_kapanis_ready = ready(|f| f.cpf_shell_c2_program_kapanis)
        && crate::cpfshellc2programkapanis_competitor_contract_ready();
    let b2_shell_e2e_ready = ready(|f| f.b2_shell_e2e) && b2_shell_e2e_documented();
    let competitor_ux_plan_kapanis_ready = ready(|f| f.competitor_ux_plan_kapanis)
        && competitor_ux_plan_kapanis_documented()
        && shell_b2_program_kapanis_documented()
        && shell_b2_program_kapanis_ship_lock_documented();

    let program_parity_gate_ready = ready(|f| f.program_parity_gate)
        && cpf_shell_c2_program_kapanis_ready
        && b2_shell_e2e_ready
        && competitor_ux_plan_kapanis_ready;

    let cpf_shell_b2_program_kapanis_ready = program_parity_gate_ready;

    CpfShellB2ProgramKapanisStatus {
        contract,
        program_parity_gate_ready,
        cpf_shell_c2_program_kapanis_ready,
        b2_shell_e2e_ready,
        competitor_ux_plan_kapanis_ready,
        cpf_shell_b2_program_kapanis_ready,
        cpf_shell_b2_program_kapanis_last_wave: CPF_SHELL_B2_PROGRAM_KAPANIS_LAST_WAVE.into(),
    }
}

pub fn cpfshellb2programkapanis_competitor_contract_ready() -> bool {
    let st = cpfshellb2programkapanis_program_status();
    cpfshellb2programkapanis_signoff_fixture()
        .is_some_and(|f| f.contract == CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT)
        && st.cpf_shell_b2_program_kapanis_ready
        && st.program_parity_gate_ready
        && st.b2_shell_e2e_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpfshellb2programkapanis_fixture_parses() {
        let f = cpfshellb2programkapanis_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT);
        assert!(f.b2_shell_e2e);
        assert!(f.competitor_ux_plan_kapanis);
    }

    #[test]
    fn cpfshellb2programkapanis_program_gate() {
        crate::with_isolated_shell_test_env(|| {
            let st = cpfshellb2programkapanis_program_status();
            assert!(cpfshellb2programkapanis_competitor_contract_ready());
            assert!(st.cpf_shell_b2_program_kapanis_ready);
            assert!(st.b2_shell_e2e_ready);
            assert!(st.competitor_ux_plan_kapanis_ready);
        });
    }
}
