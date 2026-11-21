//! CPF-6R-7 — CPF-6R-0…4 + CPF-6 / C9 web compat kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF6R7_SIGNOFF_CONTRACT: &str = "cpf6r7-signoff-v1";
pub const CPF6R_PROGRAM_PHASES: usize = 5;
pub const CPF6R_PROGRAM_LAST_WAVE: &str = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6R7SignoffFixture {
    pub contract: String,
    pub aggregates_r0_through_r4: bool,
    pub program_parity_gate: bool,
    pub web_compat_golden_surface: bool,
    pub cpf6_web_compat: bool,
    pub c9_web_compat_competitor: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6R7ProgramStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub aggregates_r0_through_r4_ready: bool,
    pub cpf6r0_catalog_ready: bool,
    pub cpf6r1_golden_smoke_ready: bool,
    pub cpf6r2_breakage_report_ready: bool,
    pub cpf6r3_wpt_subset_ready: bool,
    pub cpf6r4_golden_fifty_ready: bool,
    pub cpf6_web_compat_ready: bool,
    pub c9_web_compat_competitor_ready: bool,
    pub cpf6r_program_ready: bool,
    pub cpf6r_phase_count: usize,
    pub cpf6r_program_last_wave: String,
}

pub fn cpf6r7_signoff_fixture() -> Option<Cpf6R7SignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6r7-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf6_web_compat_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf6-web-compat.mjs"
    ));
    SCRIPT.contains("SHELL_WEB_COMPAT_CPF6_CONTRACT")
        && SCRIPT.contains("verify-c9-web-compat-competitor.mjs")
}

fn c9_web_compat_competitor_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-c9-web-compat-competitor.mjs"
    ));
    SCRIPT.contains("verify-b9-web-compat-product.mjs")
        && SCRIPT.contains("testdata/web-compat/fixtures.json")
}

pub fn cpf6r7_program_status() -> Cpf6R7ProgramStatus {
    let fixture = cpf6r7_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6R7_SIGNOFF_CONTRACT.to_string());
    let cpf6r0_catalog_ready = crate::cpf6r0_competitor_contract_ready();
    let cpf6r1_golden_smoke_ready = crate::cpf6r1_competitor_contract_ready();
    let cpf6r2_breakage_report_ready = crate::cpf6r2_competitor_contract_ready();
    let cpf6r3_wpt_subset_ready = crate::cpf6r3_competitor_contract_ready();
    let cpf6r4_golden_fifty_ready = crate::cpf6r4_competitor_contract_ready();
    let aggregates = [
        cpf6r0_catalog_ready,
        cpf6r1_golden_smoke_ready,
        cpf6r2_breakage_report_ready,
        cpf6r3_wpt_subset_ready,
        cpf6r4_golden_fifty_ready,
    ];
    let ready = |flag: fn(&Cpf6R7SignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf6_web_compat_ready = ready(|f| f.cpf6_web_compat) && cpf6_web_compat_documented();
    let c9_web_compat_competitor_ready =
        ready(|f| f.c9_web_compat_competitor) && c9_web_compat_competitor_documented();
    let cpf6r_program_ready = aggregates.iter().copied().all(|r| r)
        && cpf6_web_compat_ready
        && c9_web_compat_competitor_ready;
    Cpf6R7ProgramStatus {
        contract,
        program_parity_gate_ready: ready(|f| f.program_parity_gate),
        aggregates_r0_through_r4_ready: ready(|f| f.aggregates_r0_through_r4)
            && aggregates.len() == CPF6R_PROGRAM_PHASES,
        cpf6r0_catalog_ready,
        cpf6r1_golden_smoke_ready,
        cpf6r2_breakage_report_ready,
        cpf6r3_wpt_subset_ready,
        cpf6r4_golden_fifty_ready,
        cpf6_web_compat_ready,
        c9_web_compat_competitor_ready,
        cpf6r_program_ready,
        cpf6r_phase_count: CPF6R_PROGRAM_PHASES,
        cpf6r_program_last_wave: CPF6R_PROGRAM_LAST_WAVE.into(),
    }
}

pub fn cpf6r7_competitor_contract_ready() -> bool {
    let st = cpf6r7_program_status();
    cpf6r7_signoff_fixture().is_some_and(|f| f.contract == CPF6R7_SIGNOFF_CONTRACT)
        && st.cpf6r_program_ready
        && st.program_parity_gate_ready
        && st.aggregates_r0_through_r4_ready
        && st.cpf6_web_compat_ready
        && st.c9_web_compat_competitor_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6r7_fixture_parses() {
        let f = cpf6r7_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6R7_SIGNOFF_CONTRACT);
        assert!(f.aggregates_r0_through_r4);
        assert!(f.cpf6_web_compat);
        assert!(f.c9_web_compat_competitor);
    }

    #[test]
    fn cpf6r7_program_gate() {
        let st = cpf6r7_program_status();
        assert_eq!(st.cpf6r_phase_count, 5);
        assert!(cpf6r7_competitor_contract_ready());
        assert!(st.cpf6r_program_ready);
        assert!(st.cpf6_web_compat_ready);
        assert!(st.c9_web_compat_competitor_ready);
    }
}
