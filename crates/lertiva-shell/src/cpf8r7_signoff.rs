//! CPF-8R-7 — CPF-8R-0 + CPF-8 / C11 DevTools program kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF8R7_SIGNOFF_CONTRACT: &str = "cpf8r7-signoff-v1";
pub const CPF8R_PROGRAM_PHASES: usize = 1;
pub const CPF8R_PROGRAM_LAST_WAVE: &str = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8R7SignoffFixture {
    pub contract: String,
    pub aggregates_r0: bool,
    pub program_parity_gate: bool,
    pub devtools_catalog_surface: bool,
    pub cpf8_devtools: bool,
    pub c11_devtools_competitor: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8R7ProgramStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub aggregates_r0_ready: bool,
    pub cpf8r0_catalog_ready: bool,
    pub cpf8_devtools_ready: bool,
    pub c11_devtools_competitor_ready: bool,
    pub cpf8r_program_ready: bool,
    pub cpf8r_phase_count: usize,
    pub cpf8r_program_last_wave: String,
}

pub fn cpf8r7_signoff_fixture() -> Option<Cpf8R7SignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf8r7-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf8_devtools_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf8-devtools.mjs"
    ));
    SCRIPT.contains("SHELL_DEVTOOLS_CPF8_CONTRACT")
        && SCRIPT.contains("verify-c11-devtools-competitor.mjs")
}

fn c11_devtools_competitor_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-c11-devtools-competitor.mjs"
    ));
    SCRIPT.contains("verify-b11-devtools-smoke.mjs")
        && SCRIPT.contains("DEVTOOLS_COMPETITOR_PARITY.md")
}

pub fn cpf8r7_program_status() -> Cpf8R7ProgramStatus {
    let fixture = cpf8r7_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF8R7_SIGNOFF_CONTRACT.to_string());
    let cpf8r0_catalog_ready = crate::cpf8r0_competitor_contract_ready();
    let ready = |flag: fn(&Cpf8R7SignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf8_devtools_ready = ready(|f| f.cpf8_devtools) && cpf8_devtools_documented();
    let c11_devtools_competitor_ready =
        ready(|f| f.c11_devtools_competitor) && c11_devtools_competitor_documented();
    let aggregates_r0_ready =
        ready(|f| f.aggregates_r0) && cpf8r0_catalog_ready && CPF8R_PROGRAM_PHASES == 1;
    let cpf8r_program_ready =
        cpf8r0_catalog_ready && cpf8_devtools_ready && c11_devtools_competitor_ready;
    Cpf8R7ProgramStatus {
        contract,
        program_parity_gate_ready: ready(|f| f.program_parity_gate),
        aggregates_r0_ready,
        cpf8r0_catalog_ready,
        cpf8_devtools_ready,
        c11_devtools_competitor_ready,
        cpf8r_program_ready,
        cpf8r_phase_count: CPF8R_PROGRAM_PHASES,
        cpf8r_program_last_wave: CPF8R_PROGRAM_LAST_WAVE.into(),
    }
}

pub fn cpf8r7_competitor_contract_ready() -> bool {
    let st = cpf8r7_program_status();
    cpf8r7_signoff_fixture().is_some_and(|f| f.contract == CPF8R7_SIGNOFF_CONTRACT)
        && st.cpf8r_program_ready
        && st.program_parity_gate_ready
        && st.aggregates_r0_ready
        && st.cpf8_devtools_ready
        && st.c11_devtools_competitor_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf8r7_fixture_parses() {
        let f = cpf8r7_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF8R7_SIGNOFF_CONTRACT);
        assert!(f.aggregates_r0);
        assert!(f.cpf8_devtools);
        assert!(f.c11_devtools_competitor);
    }

    #[test]
    fn cpf8r7_program_gate() {
        let st = cpf8r7_program_status();
        assert_eq!(st.cpf8r_phase_count, 1);
        assert!(cpf8r7_competitor_contract_ready());
        assert!(st.cpf8r_program_ready);
        assert!(st.cpf8_devtools_ready);
        assert!(st.c11_devtools_competitor_ready);
    }
}
