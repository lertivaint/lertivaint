//! CPF-5R-7 — CPF-5R-0…4 sandbox program kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF5R7_SIGNOFF_CONTRACT: &str = "cpf5r7-signoff-v1";
pub const CPF5R_PROGRAM_PHASES: usize = 5;
pub const CPF5R_PROGRAM_LAST_WAVE: &str = "0.0.92-cpf5r4-sdl-release";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5R7SignoffFixture {
    pub contract: String,
    pub aggregates_r0_through_r4: bool,
    pub program_parity_gate: bool,
    pub sandbox_sdl_golden_surface: bool,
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
    let cpf5r_program_ready = aggregates.iter().copied().all(|r| r);
    let ready = |flag: fn(&Cpf5R7SignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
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
        cpf5r_program_ready,
        cpf5r_phase_count: CPF5R_PROGRAM_PHASES,
        cpf5r_program_last_wave: CPF5R_PROGRAM_LAST_WAVE.into(),
    }
}

pub fn cpf5r7_competitor_contract_ready() -> bool {
    cpf5r7_signoff_fixture().is_some_and(|f| f.contract == CPF5R7_SIGNOFF_CONTRACT)
        && cpf5r7_program_status().cpf5r_program_ready
        && cpf5r7_program_status().program_parity_gate_ready
        && cpf5r7_program_status().aggregates_r0_through_r4_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5r7_fixture_parses() {
        let f = cpf5r7_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5R7_SIGNOFF_CONTRACT);
        assert!(f.aggregates_r0_through_r4);
    }

    #[test]
    fn cpf5r7_program_gate() {
        let st = cpf5r7_program_status();
        assert_eq!(st.cpf5r_phase_count, 5);
        assert!(cpf5r7_competitor_contract_ready());
        assert!(st.cpf5r_program_ready);
    }
}
