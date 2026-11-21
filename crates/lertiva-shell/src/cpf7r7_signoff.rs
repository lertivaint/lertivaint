//! CPF-7R-7 — CPF-7R-0…3 + CPF-7 / C10 extensions kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF7R7_SIGNOFF_CONTRACT: &str = "cpf7r7-signoff-v1";
pub const CPF7R_PROGRAM_PHASES: usize = 4;
pub const CPF7R_PROGRAM_LAST_WAVE: &str = "0.0.124-cpfshellprogramkapanis-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7R7SignoffFixture {
    pub contract: String,
    pub aggregates_r0_through_r3: bool,
    pub program_parity_gate: bool,
    pub extensions_golden_surface: bool,
    pub cpf7_extensions_mv3: bool,
    pub c10_extensions_competitor: bool,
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
    pub cpf7_extensions_mv3_ready: bool,
    pub c10_extensions_competitor_ready: bool,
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

fn cpf7_extensions_mv3_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf7-extensions-mv3.mjs"
    ));
    SCRIPT.contains("SHELL_EXTENSIONS_CPF7_CONTRACT")
        && SCRIPT.contains("verify-c10-extensions-competitor.mjs")
}

fn c10_extensions_competitor_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-c10-extensions-competitor.mjs"
    ));
    SCRIPT.contains("verify-b10-extensions-mvp.mjs")
        && SCRIPT.contains("c10_")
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
    let ready = |flag: fn(&Cpf7R7SignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf7_extensions_mv3_ready =
        ready(|f| f.cpf7_extensions_mv3) && cpf7_extensions_mv3_documented();
    let c10_extensions_competitor_ready =
        ready(|f| f.c10_extensions_competitor) && c10_extensions_competitor_documented();
    let cpf7r_program_ready = aggregates.iter().copied().all(|r| r)
        && cpf7_extensions_mv3_ready
        && c10_extensions_competitor_ready;
    Cpf7R7ProgramStatus {
        contract,
        program_parity_gate_ready: ready(|f| f.program_parity_gate),
        aggregates_r0_through_r3_ready: ready(|f| f.aggregates_r0_through_r3)
            && aggregates.len() == CPF7R_PROGRAM_PHASES,
        cpf7r0_catalog_ready,
        cpf7r1_runtime_host_ready,
        cpf7r2_sideload_ready,
        cpf7r3_golden_green_ready,
        cpf7_extensions_mv3_ready,
        c10_extensions_competitor_ready,
        cpf7r_program_ready,
        cpf7r_phase_count: CPF7R_PROGRAM_PHASES,
        cpf7r_program_last_wave: CPF7R_PROGRAM_LAST_WAVE.into(),
    }
}

pub fn cpf7r7_competitor_contract_ready() -> bool {
    let st = cpf7r7_program_status();
    cpf7r7_signoff_fixture().is_some_and(|f| f.contract == CPF7R7_SIGNOFF_CONTRACT)
        && st.cpf7r_program_ready
        && st.program_parity_gate_ready
        && st.aggregates_r0_through_r3_ready
        && st.cpf7_extensions_mv3_ready
        && st.c10_extensions_competitor_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7r7_fixture_parses() {
        let f = cpf7r7_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7R7_SIGNOFF_CONTRACT);
        assert!(f.aggregates_r0_through_r3);
        assert!(f.cpf7_extensions_mv3);
        assert!(f.c10_extensions_competitor);
    }

    #[test]
    fn cpf7r7_program_gate() {
        let st = cpf7r7_program_status();
        assert_eq!(st.cpf7r_phase_count, 4);
        assert!(cpf7r7_competitor_contract_ready());
        assert!(st.cpf7r_program_ready);
        assert!(st.cpf7_extensions_mv3_ready);
        assert!(st.c10_extensions_competitor_ready);
    }
}