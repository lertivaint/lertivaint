//! CPF-C2-PROGRAM — kabuk C2 + CPF-PROGRAM-R-7 rakip kapanışı.

use serde::{Deserialize, Serialize};

pub const CPFC2PROGRAM_SIGNOFF_CONTRACT: &str = "cpfc2program-signoff-v1";
pub const CPF_C2_PROGRAM_LAST_WAVE: &str = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfC2ProgramSignoffFixture {
    pub contract: String,
    pub cpf_program_r7_master: bool,
    pub c2_shell_competitor_gate: bool,
    pub real_competitor_r7_program: bool,
    pub shell_competitor_kapanis: bool,
    pub program_parity_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfC2ProgramStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub cpf_program_r7_ready: bool,
    pub c2_shell_competitor_ready: bool,
    pub real_competitor_r7_program_ready: bool,
    pub shell_competitor_kapanis_ready: bool,
    pub cpf_c2_program_ready: bool,
    pub cpf_c2_program_last_wave: String,
}

pub fn cpfc2program_signoff_fixture() -> Option<CpfC2ProgramSignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpfc2program-signoff-fixture.json"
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

fn real_competitor_r7_program_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-real-competitor-ux.mjs"
    ));
    SCRIPT.contains("R7 program master") && SCRIPT.contains("cpfprogramr7_program_gate")
}

fn shell_competitor_kapanis_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SHELL_COMPETITOR_PARITY.md"
    ));
    DOC.contains("verify-cpfprogramr7-program-signoff.mjs")
        && DOC.contains("verify-c2-shell-competitor.mjs")
        && DOC.contains("CPF-C2-PROGRAM")
}

pub fn cpfc2program_program_status() -> CpfC2ProgramStatus {
    let fixture = cpfc2program_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPFC2PROGRAM_SIGNOFF_CONTRACT.to_string());
    let ready = |flag: fn(&CpfC2ProgramSignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);

    let cpf_program_r7_ready =
        ready(|f| f.cpf_program_r7_master) && crate::cpfprogramr7_competitor_contract_ready();
    let c2_shell_competitor_ready =
        ready(|f| f.c2_shell_competitor_gate) && c2_shell_competitor_documented();
    let real_competitor_r7_program_ready =
        ready(|f| f.real_competitor_r7_program) && real_competitor_r7_program_documented();
    let shell_competitor_kapanis_ready =
        ready(|f| f.shell_competitor_kapanis) && shell_competitor_kapanis_documented();

    let program_parity_gate_ready = ready(|f| f.program_parity_gate)
        && cpf_program_r7_ready
        && c2_shell_competitor_ready
        && real_competitor_r7_program_ready
        && shell_competitor_kapanis_ready;

    let cpf_c2_program_ready = program_parity_gate_ready;

    CpfC2ProgramStatus {
        contract,
        program_parity_gate_ready,
        cpf_program_r7_ready,
        c2_shell_competitor_ready,
        real_competitor_r7_program_ready,
        shell_competitor_kapanis_ready,
        cpf_c2_program_ready,
        cpf_c2_program_last_wave: CPF_C2_PROGRAM_LAST_WAVE.into(),
    }
}

pub fn cpfc2program_competitor_contract_ready() -> bool {
    let st = cpfc2program_program_status();
    cpfc2program_signoff_fixture().is_some_and(|f| f.contract == CPFC2PROGRAM_SIGNOFF_CONTRACT)
        && st.cpf_c2_program_ready
        && st.program_parity_gate_ready
        && st.cpf_program_r7_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpfc2program_fixture_parses() {
        let f = cpfc2program_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPFC2PROGRAM_SIGNOFF_CONTRACT);
        assert!(f.cpf_program_r7_master);
        assert!(f.c2_shell_competitor_gate);
    }

    #[test]
    fn cpfc2program_program_gate() {
        crate::with_isolated_shell_test_env(|| {
            let st = cpfc2program_program_status();
            assert!(cpfc2program_competitor_contract_ready());
            assert!(st.cpf_c2_program_ready);
            assert!(st.cpf_program_r7_ready);
            assert!(st.c2_shell_competitor_ready);
        });
    }
}
