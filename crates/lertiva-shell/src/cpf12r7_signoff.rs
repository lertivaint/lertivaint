//! CPF-12R-7 — mobil ship gate + CPF-12 / C12 program kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF12R7_SIGNOFF_CONTRACT: &str = "cpf12r7-signoff-v1";
pub const CPF12R_PROGRAM_PHASES: usize = 1;
pub const CPF12R_PROGRAM_LAST_WAVE: &str = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf12R7SignoffFixture {
    pub contract: String,
    pub aggregates_r0: bool,
    pub program_parity_gate: bool,
    pub mobile_surface: bool,
    pub cpf12_mobile: bool,
    pub c12_mobile_competitor: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf12R7ProgramStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub aggregates_r0_ready: bool,
    pub cpf12r0_ship_ready: bool,
    pub cpf12_mobile_ready: bool,
    pub c12_mobile_competitor_ready: bool,
    pub cpf12r_program_ready: bool,
    pub cpf12r_phase_count: usize,
    pub cpf12r_program_last_wave: String,
}

pub fn cpf12r7_signoff_fixture() -> Option<Cpf12R7SignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf12r7-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf12_mobile_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf12-mobile.mjs"
    ));
    SCRIPT.contains("SHELL_MOBILE_CPF12_CONTRACT")
        && SCRIPT.contains("verify-c12-mobile-competitor.mjs")
}

fn c12_mobile_competitor_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-c12-mobile-competitor.mjs"
    ));
    SCRIPT.contains("verify-b12-mobile-ship-gate.mjs") && SCRIPT.contains("c12_competitor")
}

fn cpf12r0_ship_gate() -> bool {
    lertiva_mobile::cpf12_competitor_contract_ready()
}

pub fn cpf12r7_program_status() -> Cpf12R7ProgramStatus {
    let fixture = cpf12r7_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF12R7_SIGNOFF_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf12R7SignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf12r0_ship_ready = ready(|f| f.aggregates_r0) && cpf12r0_ship_gate();
    let cpf12_mobile_ready = ready(|f| f.cpf12_mobile) && cpf12_mobile_documented();
    let c12_mobile_competitor_ready =
        ready(|f| f.c12_mobile_competitor) && c12_mobile_competitor_documented();
    let aggregates_r0_ready = cpf12r0_ship_ready && CPF12R_PROGRAM_PHASES == 1;
    let cpf12r_program_ready =
        cpf12r0_ship_ready && cpf12_mobile_ready && c12_mobile_competitor_ready;
    Cpf12R7ProgramStatus {
        contract,
        program_parity_gate_ready: ready(|f| f.program_parity_gate),
        aggregates_r0_ready,
        cpf12r0_ship_ready,
        cpf12_mobile_ready,
        c12_mobile_competitor_ready,
        cpf12r_program_ready,
        cpf12r_phase_count: CPF12R_PROGRAM_PHASES,
        cpf12r_program_last_wave: CPF12R_PROGRAM_LAST_WAVE.into(),
    }
}

pub fn cpf12r7_competitor_contract_ready() -> bool {
    let st = cpf12r7_program_status();
    cpf12r7_signoff_fixture().is_some_and(|f| f.contract == CPF12R7_SIGNOFF_CONTRACT)
        && st.cpf12r_program_ready
        && st.program_parity_gate_ready
        && st.aggregates_r0_ready
        && st.cpf12_mobile_ready
        && st.c12_mobile_competitor_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf12r7_fixture_parses() {
        let f = cpf12r7_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF12R7_SIGNOFF_CONTRACT);
        assert!(f.aggregates_r0);
        assert!(f.cpf12_mobile);
        assert!(f.c12_mobile_competitor);
    }

    #[test]
    fn cpf12r7_program_gate() {
        let st = cpf12r7_program_status();
        assert_eq!(st.cpf12r_phase_count, 1);
        assert!(cpf12r7_competitor_contract_ready());
        assert!(st.cpf12r_program_ready);
        assert!(st.cpf12r0_ship_ready);
        assert!(st.cpf12_mobile_ready);
        assert!(st.c12_mobile_competitor_ready);
    }
}
