//! CPF-11R-7 — Lertiva Zip/Arc/Page + CPF-11 / C6 program kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF11R7_SIGNOFF_CONTRACT: &str = "cpf11r7-signoff-v1";
pub const CPF11R_PROGRAM_PHASES: usize = 1;
pub const CPF11R_PROGRAM_LAST_WAVE: &str = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf11R7SignoffFixture {
    pub contract: String,
    pub aggregates_r0: bool,
    pub program_parity_gate: bool,
    pub lertiva_integration_surface: bool,
    pub cpf11_lertiva: bool,
    pub c6_lertiva_competitor: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf11R7ProgramStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub aggregates_r0_ready: bool,
    pub cpf11r0_zip_arc_page_ready: bool,
    pub cpf11_lertiva_ready: bool,
    pub c6_lertiva_competitor_ready: bool,
    pub cpf11r_program_ready: bool,
    pub cpf11r_phase_count: usize,
    pub cpf11r_program_last_wave: String,
}

pub fn cpf11r7_signoff_fixture() -> Option<Cpf11R7SignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf11r7-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf11_lertiva_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf11-lertiva-integration.mjs"
    ));
    SCRIPT.contains("SHELL_LERTIVA_CPF11_CONTRACT")
        && SCRIPT.contains("verify-c6-lertiva-competitor.mjs")
}

fn c6_lertiva_competitor_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-c6-lertiva-competitor.mjs"
    ));
    SCRIPT.contains("verify-b6-lertiva-roundtrip.mjs") && SCRIPT.contains("c6_tenant")
}

fn cpf11r0_zip_arc_page_gate() -> bool {
    lertiva_bridge::cpf11_zip_arc_page_contract_ready()
}

pub fn cpf11r7_program_status() -> Cpf11R7ProgramStatus {
    let fixture = cpf11r7_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF11R7_SIGNOFF_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf11R7SignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf11r0_zip_arc_page_ready = ready(|f| f.aggregates_r0) && cpf11r0_zip_arc_page_gate();
    let cpf11_lertiva_ready = ready(|f| f.cpf11_lertiva) && cpf11_lertiva_documented();
    let c6_lertiva_competitor_ready =
        ready(|f| f.c6_lertiva_competitor) && c6_lertiva_competitor_documented();
    let aggregates_r0_ready = cpf11r0_zip_arc_page_ready && CPF11R_PROGRAM_PHASES == 1;
    let cpf11r_program_ready =
        cpf11r0_zip_arc_page_ready && cpf11_lertiva_ready && c6_lertiva_competitor_ready;
    Cpf11R7ProgramStatus {
        contract,
        program_parity_gate_ready: ready(|f| f.program_parity_gate),
        aggregates_r0_ready,
        cpf11r0_zip_arc_page_ready,
        cpf11_lertiva_ready,
        c6_lertiva_competitor_ready,
        cpf11r_program_ready,
        cpf11r_phase_count: CPF11R_PROGRAM_PHASES,
        cpf11r_program_last_wave: CPF11R_PROGRAM_LAST_WAVE.into(),
    }
}

pub fn cpf11r7_competitor_contract_ready() -> bool {
    let st = cpf11r7_program_status();
    cpf11r7_signoff_fixture().is_some_and(|f| f.contract == CPF11R7_SIGNOFF_CONTRACT)
        && st.cpf11r_program_ready
        && st.program_parity_gate_ready
        && st.aggregates_r0_ready
        && st.cpf11_lertiva_ready
        && st.c6_lertiva_competitor_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf11r7_fixture_parses() {
        let f = cpf11r7_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF11R7_SIGNOFF_CONTRACT);
        assert!(f.aggregates_r0);
        assert!(f.cpf11_lertiva);
        assert!(f.c6_lertiva_competitor);
    }

    #[test]
    fn cpf11r7_program_gate() {
        let st = cpf11r7_program_status();
        assert_eq!(st.cpf11r_phase_count, 1);
        assert!(cpf11r7_competitor_contract_ready());
        assert!(st.cpf11r_program_ready);
        assert!(st.cpf11r0_zip_arc_page_ready);
        assert!(st.cpf11_lertiva_ready);
        assert!(st.c6_lertiva_competitor_ready);
    }
}
