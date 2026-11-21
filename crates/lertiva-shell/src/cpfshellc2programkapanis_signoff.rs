//! CPF-SHELL-C2-PROGRAM-KAPANIS — real-competitor program + C2 kabuk kapanışı.

use serde::{Deserialize, Serialize};

pub const CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT: &str = "cpfshellc2programkapanis-signoff-v1";
pub const CPF_SHELL_C2_PROGRAM_KAPANIS_LAST_WAVE: &str =
    "0.0.129-cpfshellprogramstackkapanis-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfShellC2ProgramKapanisSignoffFixture {
    pub contract: String,
    pub cpf_shell_real_competitor_program: bool,
    pub c2_shell_competitor: bool,
    pub shell_competitor_parity_kapanis_footer: bool,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfShellC2ProgramKapanisStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf_shell_real_competitor_program_ready: bool,
    pub c2_shell_competitor_ready: bool,
    pub shell_competitor_parity_kapanis_footer_ready: bool,
    pub cpf_shell_c2_program_kapanis_ready: bool,
    pub cpf_shell_c2_program_kapanis_last_wave: String,
}

pub fn cpfshellc2programkapanis_signoff_fixture() -> Option<CpfShellC2ProgramKapanisSignoffFixture>
{
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpfshellc2programkapanis-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn c2_shell_competitor_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-c2-shell-competitor.mjs"
    ));
    SCRIPT.contains("verify-b2-shell-e2e.mjs") && SCRIPT.contains("c2_shell_competitor_gate")
}

fn shell_competitor_parity_kapanis_footer_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SHELL_COMPETITOR_PARITY.md"
    ));
    [
        "CPF-SHELL-C2-PROGRAM-KAPANIS",
        "verify-cpf8r7-program-signoff.mjs",
        "verify-cpf12r7-program-signoff.mjs",
        "verify-cpfprogramr7-program-signoff.mjs",
        "verify-cpfc2program-program-signoff.mjs",
        "verify-cpfshellrealcompetitorprogram-program-signoff.mjs",
        "verify-real-competitor-ux.mjs",
        "verify-cpfshellc2programkapanis-program-signoff.mjs",
    ]
    .iter()
    .all(|needle| DOC.contains(needle))
}

fn shell_c2_program_kapanis_ship_lock_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/cpf0-ship-lock-verify.sh"
    ));
    [
        "verify-c2-shell-competitor.mjs",
        "verify-cpfshellrealcompetitorprogram-program-signoff.mjs",
        "verify-real-competitor-ux.mjs",
        "verify-cpfshellc2programkapanis-program-signoff.mjs",
    ]
    .iter()
    .all(|needle| SCRIPT.contains(needle))
}

pub fn cpfshellc2programkapanis_program_status() -> CpfShellC2ProgramKapanisStatus {
    let fixture = cpfshellc2programkapanis_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT.to_string());
    let ready = |flag: fn(&CpfShellC2ProgramKapanisSignoffFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };

    let cpf_shell_real_competitor_program_ready = ready(|f| f.cpf_shell_real_competitor_program)
        && crate::cpfshellrealcompetitorprogram_competitor_contract_ready();
    let c2_shell_competitor_ready =
        ready(|f| f.c2_shell_competitor) && c2_shell_competitor_documented();
    let shell_competitor_parity_kapanis_footer_ready =
        ready(|f| f.shell_competitor_parity_kapanis_footer)
            && shell_competitor_parity_kapanis_footer_documented()
            && shell_c2_program_kapanis_ship_lock_documented();

    let program_parity_gate_ready = ready(|f| f.program_parity_gate)
        && cpf_shell_real_competitor_program_ready
        && c2_shell_competitor_ready
        && shell_competitor_parity_kapanis_footer_ready;

    let cpf_shell_c2_program_kapanis_ready = program_parity_gate_ready;

    CpfShellC2ProgramKapanisStatus {
        contract,
        program_parity_gate_ready,
        cpf_shell_real_competitor_program_ready,
        c2_shell_competitor_ready,
        shell_competitor_parity_kapanis_footer_ready,
        cpf_shell_c2_program_kapanis_ready,
        cpf_shell_c2_program_kapanis_last_wave: CPF_SHELL_C2_PROGRAM_KAPANIS_LAST_WAVE.into(),
    }
}

pub fn cpfshellc2programkapanis_competitor_contract_ready() -> bool {
    let st = cpfshellc2programkapanis_program_status();
    cpfshellc2programkapanis_signoff_fixture()
        .is_some_and(|f| f.contract == CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT)
        && st.cpf_shell_c2_program_kapanis_ready
        && st.program_parity_gate_ready
        && st.c2_shell_competitor_ready
        && st.shell_competitor_parity_kapanis_footer_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpfshellc2programkapanis_fixture_parses() {
        let f = cpfshellc2programkapanis_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT);
        assert!(f.c2_shell_competitor);
        assert!(f.shell_competitor_parity_kapanis_footer);
    }

    #[test]
    fn cpfshellc2programkapanis_program_gate() {
        crate::with_isolated_shell_test_env(|| {
            let st = cpfshellc2programkapanis_program_status();
            assert!(cpfshellc2programkapanis_competitor_contract_ready());
            assert!(st.cpf_shell_c2_program_kapanis_ready);
            assert!(st.c2_shell_competitor_ready);
            assert!(st.shell_competitor_parity_kapanis_footer_ready);
        });
    }
}
