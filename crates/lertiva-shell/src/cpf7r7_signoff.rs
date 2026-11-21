//! CPF-7R-7 — CPF-7R-0…3 extensions MV3 program kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF7R7_SIGNOFF_CONTRACT: &str = "cpf7r7-signoff-v1";
pub const CPF7R_PROGRAM_PHASES: usize = 4;
pub const CPF7R_PROGRAM_LAST_WAVE: &str = "0.0.103-cpf7r3-golden-green";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7R7SignoffFixture {
    pub contract: String,
    pub aggregates_r0_through_r3: bool,
    pub program_parity_gate: bool,
    pub extensions_golden_surface: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7R7ProgramStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub aggregates_r0_through_r3_ready: bool,
    pub cpf7r0_catalog_ready: bool,
    pub cpf7r1_runtime_host_ready: bool,
    pub cpf7r2_sideload_ready: bool,
    pub cpf7r3_golden_green_ready: bool,
    pub cpf7r_program_ready: bool,
    pub cpf7r_phase_count: usize,
    pub cpf7r_program_last_wave: String,
}

pub fn cpf7r7_signoff_fixture() -> Option<Cpf7R7SignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7r7-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7r7_program_status() -> Cpf7R7ProgramStatus {
    let fixture = cpf7r7_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7R7_SIGNOFF_CONTRACT.to_string());
    let cpf7r0_catalog_ready = crate::cpf7r0_competitor_contract_ready();
    let cpf7r1_runtime_host_ready = crate::cpf7r1_competitor_contract_ready();
    let cpf7r2_sideload_ready = crate::cpf7r2_competitor_contract_ready();
    let cpf7r3_golden_green_ready = crate::cpf7r3_competitor_contract_ready();
    let aggregates = [
        cpf7r0_catalog_ready,
        cpf7r1_runtime_host_ready,
        cpf7r2_sideload_ready,
        cpf7r3_golden_green_ready,
    ];
    let cpf7r_program_ready = aggregates.iter().copied().all(|r| r);
    let ready = |flag: fn(&Cpf7R7SignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf7R7ProgramStatus {
        contract,
        program_parity_gate_ready: ready(|f| f.program_parity_gate),
        aggregates_r0_through_r3_ready: ready(|f| f.aggregates_r0_through_r3)
            && aggregates.len() == CPF7R_PROGRAM_PHASES,
        cpf7r0_catalog_ready,
        cpf7r1_runtime_host_ready,
        cpf7r2_sideload_ready,
        cpf7r3_golden_green_ready,
        cpf7r_program_ready,
        cpf7r_phase_count: CPF7R_PROGRAM_PHASES,
        cpf7r_program_last_wave: CPF7R_PROGRAM_LAST_WAVE.into(),
    }
}

pub fn cpf7r7_competitor_contract_ready() -> bool {
    cpf7r7_signoff_fixture().is_some_and(|f| f.contract == CPF7R7_SIGNOFF_CONTRACT)
        && cpf7r7_program_status().cpf7r_program_ready
        && cpf7r7_program_status().program_parity_gate_ready
        && cpf7r7_program_status().aggregates_r0_through_r3_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7r7_fixture_parses() {
        let f = cpf7r7_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7R7_SIGNOFF_CONTRACT);
        assert!(f.aggregates_r0_through_r3);
    }

    #[test]
    fn cpf7r7_program_gate() {
        let st = cpf7r7_program_status();
        assert_eq!(st.cpf7r_phase_count, 4);
        assert!(cpf7r7_competitor_contract_ready());
        assert!(st.cpf7r_program_ready);
    }
}
