//! CPF-10R-7 — dağıtım vitrin + CPF-10 / C7 program kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF10R7_SIGNOFF_CONTRACT: &str = "cpf10r7-signoff-v1";
pub const CPF10R_PROGRAM_PHASES: usize = 1;
pub const CPF10R_PROGRAM_LAST_WAVE: &str = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf10R7SignoffFixture {
    pub contract: String,
    pub aggregates_r0: bool,
    pub program_parity_gate: bool,
    pub distribution_surface: bool,
    pub cpf10_distribution: bool,
    pub c7_distribution_competitor: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf10R7ProgramStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub aggregates_r0_ready: bool,
    pub cpf10r0_distribution_ready: bool,
    pub cpf10_distribution_ready: bool,
    pub c7_distribution_competitor_ready: bool,
    pub cpf10r_program_ready: bool,
    pub cpf10r_phase_count: usize,
    pub cpf10r_program_last_wave: String,
}

pub fn cpf10r7_signoff_fixture() -> Option<Cpf10R7SignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf10r7-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf10_distribution_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf10-distribution.mjs"
    ));
    SCRIPT.contains("SHELL_DISTRIBUTION_CPF10_CONTRACT")
        && SCRIPT.contains("verify-c7-distribution-competitor.mjs")
}

fn c7_distribution_competitor_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-c7-distribution-competitor.mjs"
    ));
    SCRIPT.contains("verify-b7-distribution-product.mjs")
        && SCRIPT.contains("verify-product-finish-pf09-distribution.mjs")
}

fn cpf10r0_distribution_gate() -> bool {
    lertiva_core::distribution::cpf10_distribution_contract_ready()
}

pub fn cpf10r7_program_status() -> Cpf10R7ProgramStatus {
    let fixture = cpf10r7_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF10R7_SIGNOFF_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf10R7SignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf10r0_distribution_ready = ready(|f| f.aggregates_r0) && cpf10r0_distribution_gate();
    let cpf10_distribution_ready =
        ready(|f| f.cpf10_distribution) && cpf10_distribution_documented();
    let c7_distribution_competitor_ready =
        ready(|f| f.c7_distribution_competitor) && c7_distribution_competitor_documented();
    let aggregates_r0_ready = cpf10r0_distribution_ready && CPF10R_PROGRAM_PHASES == 1;
    let cpf10r_program_ready =
        cpf10r0_distribution_ready && cpf10_distribution_ready && c7_distribution_competitor_ready;
    Cpf10R7ProgramStatus {
        contract,
        program_parity_gate_ready: ready(|f| f.program_parity_gate),
        aggregates_r0_ready,
        cpf10r0_distribution_ready,
        cpf10_distribution_ready,
        c7_distribution_competitor_ready,
        cpf10r_program_ready,
        cpf10r_phase_count: CPF10R_PROGRAM_PHASES,
        cpf10r_program_last_wave: CPF10R_PROGRAM_LAST_WAVE.into(),
    }
}

pub fn cpf10r7_competitor_contract_ready() -> bool {
    let st = cpf10r7_program_status();
    cpf10r7_signoff_fixture().is_some_and(|f| f.contract == CPF10R7_SIGNOFF_CONTRACT)
        && st.cpf10r_program_ready
        && st.program_parity_gate_ready
        && st.aggregates_r0_ready
        && st.cpf10_distribution_ready
        && st.c7_distribution_competitor_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf10r7_fixture_parses() {
        let f = cpf10r7_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF10R7_SIGNOFF_CONTRACT);
        assert!(f.aggregates_r0);
        assert!(f.cpf10_distribution);
        assert!(f.c7_distribution_competitor);
    }

    #[test]
    fn cpf10r7_program_gate() {
        let st = cpf10r7_program_status();
        assert_eq!(st.cpf10r_phase_count, 1);
        assert!(cpf10r7_competitor_contract_ready());
        assert!(st.cpf10r_program_ready);
        assert!(st.cpf10r0_distribution_ready);
        assert!(st.cpf10_distribution_ready);
        assert!(st.c7_distribution_competitor_ready);
    }
}
