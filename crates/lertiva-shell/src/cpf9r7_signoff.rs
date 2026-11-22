//! CPF-9R-7 — sync roundtrip + CPF-9 / C13 program kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF9R7_SIGNOFF_CONTRACT: &str = "cpf9r7-signoff-v1";
pub const CPF9R_PROGRAM_PHASES: usize = 1;
pub const CPF9R_PROGRAM_LAST_WAVE: &str = "0.0.128-cpfshellb2programkapanis-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9R7SignoffFixture {
    pub contract: String,
    pub aggregates_r0: bool,
    pub program_parity_gate: bool,
    pub sync_pwa_surface: bool,
    pub cpf9_sync_pwa: bool,
    pub c13_sync_competitor: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9R7ProgramStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub aggregates_r0_ready: bool,
    pub cpf9r0_roundtrip_ready: bool,
    pub cpf9_sync_pwa_ready: bool,
    pub c13_sync_competitor_ready: bool,
    pub cpf9r_program_ready: bool,
    pub cpf9r_phase_count: usize,
    pub cpf9r_program_last_wave: String,
}

pub fn cpf9r7_signoff_fixture() -> Option<Cpf9R7SignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf9r7-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn cpf9_sync_pwa_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf9-sync-pwa.mjs"
    ));
    SCRIPT.contains("SHELL_SYNC_CPF9_CONTRACT")
        && (SCRIPT.contains("verify-cpf9-sync-sp4-c13-production-gate.mjs")
            || SCRIPT.contains("verify-c13-sync-competitor.mjs"))
        && SCRIPT.contains("verify-cpf9-sync-sp6-field-100-signoff.mjs")
}

fn c13_sync_competitor_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-c13-sync-competitor.mjs"
    ));
    SCRIPT.contains("verify-b13-sync-mvp.mjs") && SCRIPT.contains("c13_")
}

fn cpf9r0_sync_roundtrip_gate() -> bool {
    lertiva_sync::cpf9_local_first_default() && lertiva_sync::cpf9_two_device_roundtrip_ready()
}

pub fn cpf9r7_program_status() -> Cpf9R7ProgramStatus {
    let fixture = cpf9r7_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF9R7_SIGNOFF_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf9R7SignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf9r0_roundtrip_ready = ready(|f| f.aggregates_r0) && cpf9r0_sync_roundtrip_gate();
    let cpf9_sync_pwa_ready = ready(|f| f.cpf9_sync_pwa) && cpf9_sync_pwa_documented();
    let c13_sync_competitor_ready =
        ready(|f| f.c13_sync_competitor) && c13_sync_competitor_documented();
    let aggregates_r0_ready = cpf9r0_roundtrip_ready && CPF9R_PROGRAM_PHASES == 1;
    let cpf9r_program_ready =
        cpf9r0_roundtrip_ready && cpf9_sync_pwa_ready && c13_sync_competitor_ready;
    Cpf9R7ProgramStatus {
        contract,
        program_parity_gate_ready: ready(|f| f.program_parity_gate),
        aggregates_r0_ready,
        cpf9r0_roundtrip_ready,
        cpf9_sync_pwa_ready,
        c13_sync_competitor_ready,
        cpf9r_program_ready,
        cpf9r_phase_count: CPF9R_PROGRAM_PHASES,
        cpf9r_program_last_wave: CPF9R_PROGRAM_LAST_WAVE.into(),
    }
}

pub fn cpf9r7_competitor_contract_ready() -> bool {
    let st = cpf9r7_program_status();
    cpf9r7_signoff_fixture().is_some_and(|f| f.contract == CPF9R7_SIGNOFF_CONTRACT)
        && st.cpf9r_program_ready
        && st.program_parity_gate_ready
        && st.aggregates_r0_ready
        && st.cpf9_sync_pwa_ready
        && st.c13_sync_competitor_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf9r7_fixture_parses() {
        let f = cpf9r7_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF9R7_SIGNOFF_CONTRACT);
        assert!(f.aggregates_r0);
        assert!(f.cpf9_sync_pwa);
        assert!(f.c13_sync_competitor);
    }

    #[test]
    fn cpf9r7_program_gate() {
        let st = cpf9r7_program_status();
        assert_eq!(st.cpf9r_phase_count, 1);
        assert!(cpf9r7_competitor_contract_ready());
        assert!(st.cpf9r_program_ready);
        assert!(st.cpf9r0_roundtrip_ready);
        assert!(st.cpf9_sync_pwa_ready);
        assert!(st.c13_sync_competitor_ready);
    }
}
