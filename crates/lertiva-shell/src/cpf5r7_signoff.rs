//! CPF-5R-7 — CPF-5R-0…4 + CPF-5 / C4 sandbox kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF5R7_SIGNOFF_CONTRACT: &str = "cpf5r7-signoff-v1";
pub const CPF5R_PROGRAM_PHASES: usize = 5;
pub const CPF5R_PROGRAM_LAST_WAVE: &str = "0.0.125-cpfshellchromeprogramcomplete-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5R7SignoffFixture {
    pub contract: String,
    pub aggregates_r0_through_r4: bool,
    pub program_parity_gate: bool,
    pub sandbox_sdl_golden_surface: bool,
    pub cpf5_sandbox_security: bool,
    pub c4_sandbox_competitor: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5R7ProgramStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub aggregates_r0_through_r4_ready: bool,
    pub cpf5r0_platform_ready: bool,
    pub cpf5r1_macos_ready: bool,
    pub cpf5r2_windows_ready: bool,
    pub cpf5r3_security_ready: bool,
    pub cpf5r4_sdl_ready: bool,
    pub cpf5_sandbox_security_ready: bool,
    pub c4_sandbox_competitor_ready: bool,
    pub cpf5r_program_ready: bool,
    pub cpf5r_phase_count: usize,
    pub cpf5r_program_last_wave: String,
}

pub fn cpf5r7_signoff_fixture() -> Option<Cpf5R7SignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5r7-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf5_sandbox_security_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf5-sandbox-security.mjs"
    ));
    SCRIPT.contains("SHELL_SANDBOX_CPF5_CONTRACT")
        && SCRIPT.contains("verify-b4-sandbox-linux-parity.mjs")
}

fn c4_sandbox_competitor_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-c4-sandbox-competitor.mjs"
    ));
    SCRIPT.contains("verify-b4-sandbox-linux-parity.mjs")
        && SCRIPT.contains("c4_sandbox_competitor_gate")
}

pub fn cpf5r7_program_status() -> Cpf5R7ProgramStatus {
    let fixture = cpf5r7_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5R7_SIGNOFF_CONTRACT.to_string());
    let cpf5r0_platform_ready = crate::cpf5r0_competitor_contract_ready();
    let cpf5r1_macos_ready = crate::cpf5r1_competitor_contract_ready();
    let cpf5r2_windows_ready = crate::cpf5r2_competitor_contract_ready();
    let cpf5r3_security_ready = crate::cpf5r3_competitor_contract_ready();
    let cpf5r4_sdl_ready = crate::cpf5r4_competitor_contract_ready();
    let aggregates = [
        cpf5r0_platform_ready,
        cpf5r1_macos_ready,
        cpf5r2_windows_ready,
        cpf5r3_security_ready,
        cpf5r4_sdl_ready,
    ];
    let ready = |flag: fn(&Cpf5R7SignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf5_sandbox_security_ready =
        ready(|f| f.cpf5_sandbox_security) && cpf5_sandbox_security_documented();
    let c4_sandbox_competitor_ready =
        ready(|f| f.c4_sandbox_competitor) && c4_sandbox_competitor_documented();
    let cpf5r_program_ready = aggregates.iter().copied().all(|r| r)
        && cpf5_sandbox_security_ready
        && c4_sandbox_competitor_ready;
    Cpf5R7ProgramStatus {
        contract,
        program_parity_gate_ready: ready(|f| f.program_parity_gate),
        aggregates_r0_through_r4_ready: ready(|f| f.aggregates_r0_through_r4)
            && aggregates.len() == CPF5R_PROGRAM_PHASES,
        cpf5r0_platform_ready,
        cpf5r1_macos_ready,
        cpf5r2_windows_ready,
        cpf5r3_security_ready,
        cpf5r4_sdl_ready,
        cpf5_sandbox_security_ready,
        c4_sandbox_competitor_ready,
        cpf5r_program_ready,
        cpf5r_phase_count: CPF5R_PROGRAM_PHASES,
        cpf5r_program_last_wave: CPF5R_PROGRAM_LAST_WAVE.into(),
    }
}

pub fn cpf5r7_competitor_contract_ready() -> bool {
    let st = cpf5r7_program_status();
    cpf5r7_signoff_fixture().is_some_and(|f| f.contract == CPF5R7_SIGNOFF_CONTRACT)
        && st.cpf5r_program_ready
        && st.program_parity_gate_ready
        && st.aggregates_r0_through_r4_ready
        && st.cpf5_sandbox_security_ready
        && st.c4_sandbox_competitor_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5r7_fixture_parses() {
        let f = cpf5r7_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5R7_SIGNOFF_CONTRACT);
        assert!(f.aggregates_r0_through_r4);
        assert!(f.cpf5_sandbox_security);
        assert!(f.c4_sandbox_competitor);
    }

    #[test]
    fn cpf5r7_program_gate() {
        let st = cpf5r7_program_status();
        assert_eq!(st.cpf5r_phase_count, 5);
        assert!(cpf5r7_competitor_contract_ready());
        assert!(st.cpf5r_program_ready);
        assert!(st.cpf5_sandbox_security_ready);
        assert!(st.c4_sandbox_competitor_ready);
    }
}
