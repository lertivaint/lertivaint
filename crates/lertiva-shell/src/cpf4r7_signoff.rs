//! CPF-4R-7 — CPF-4R-0…6 + CPF-4.3/4.4 + R5 checklist program kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF4R7_SIGNOFF_CONTRACT: &str = "cpf4r7-signoff-v1";
pub const CPF4R_PROGRAM_PHASES: usize = 7;
pub const CPF4R_PROGRAM_LAST_WAVE: &str = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R7SignoffFixture {
    pub contract: String,
    pub aggregates_r0_through_r6: bool,
    pub program_parity_gate: bool,
    pub daily_driver_multi_window_flow: bool,
    pub cpf4_3_bookmark_dnd: bool,
    pub cpf4_4_download_shelf: bool,
    pub real_competitor_r5_checklist: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R7ProgramStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub aggregates_r0_through_r6_ready: bool,
    pub cpf4r0_daily_ready: bool,
    pub cpf4r1_omnibox_ready: bool,
    pub cpf4r2_tabs_ready: bool,
    pub cpf4r3_session_ready: bool,
    pub cpf4r4_profiles_ready: bool,
    pub cpf4r5_ui_ready: bool,
    pub cpf4r6_windows_ready: bool,
    pub cpf4_3_bookmark_dnd_ready: bool,
    pub cpf4_4_download_shelf_ready: bool,
    pub real_competitor_r5_ready: bool,
    pub cpf4r_program_ready: bool,
    pub cpf4r_phase_count: usize,
    pub cpf4r_program_last_wave: String,
}

pub fn cpf4r7_signoff_fixture() -> Option<Cpf4R7SignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4r7-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn real_competitor_r5_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-real-competitor-ux.mjs"
    ));
    SCRIPT.contains("R5 daily-driver shell checklist") && SCRIPT.contains("shell_cancel_download")
}

pub fn cpf4r7_program_status() -> Cpf4R7ProgramStatus {
    let fixture = cpf4r7_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF4R7_SIGNOFF_CONTRACT.to_string());
    let cpf4r0_daily_ready = crate::cpf4r0_competitor_contract_ready();
    let cpf4r1_omnibox_ready = crate::cpf4r1_competitor_contract_ready();
    let cpf4r2_tabs_ready = crate::cpf4r2_competitor_contract_ready();
    let cpf4r3_session_ready = crate::cpf4r3_competitor_contract_ready();
    let cpf4r4_profiles_ready = crate::cpf4r4_competitor_contract_ready();
    let cpf4r5_ui_ready = crate::cpf4r5_competitor_contract_ready();
    let cpf4r6_windows_ready = crate::cpf4r6_competitor_contract_ready();
    let aggregates = [
        cpf4r0_daily_ready,
        cpf4r1_omnibox_ready,
        cpf4r2_tabs_ready,
        cpf4r3_session_ready,
        cpf4r4_profiles_ready,
        cpf4r5_ui_ready,
        cpf4r6_windows_ready,
    ];
    let ready = |flag: fn(&Cpf4R7SignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let cpf4_3_bookmark_dnd_ready =
        ready(|f| f.cpf4_3_bookmark_dnd) && crate::cpf4_bookmark_dnd_contract_ready();
    let cpf4_4_download_shelf_ready =
        ready(|f| f.cpf4_4_download_shelf) && crate::cpf4_download_shelf_contract_ready();
    let real_competitor_r5_ready =
        ready(|f| f.real_competitor_r5_checklist) && real_competitor_r5_documented();
    let cpf4r_program_ready = aggregates.iter().copied().all(|r| r)
        && cpf4_3_bookmark_dnd_ready
        && cpf4_4_download_shelf_ready
        && real_competitor_r5_ready;
    Cpf4R7ProgramStatus {
        contract,
        program_parity_gate_ready: ready(|f| f.program_parity_gate),
        aggregates_r0_through_r6_ready: ready(|f| f.aggregates_r0_through_r6)
            && aggregates.len() == CPF4R_PROGRAM_PHASES,
        cpf4r0_daily_ready,
        cpf4r1_omnibox_ready,
        cpf4r2_tabs_ready,
        cpf4r3_session_ready,
        cpf4r4_profiles_ready,
        cpf4r5_ui_ready,
        cpf4r6_windows_ready,
        cpf4_3_bookmark_dnd_ready,
        cpf4_4_download_shelf_ready,
        real_competitor_r5_ready,
        cpf4r_program_ready,
        cpf4r_phase_count: CPF4R_PROGRAM_PHASES,
        cpf4r_program_last_wave: CPF4R_PROGRAM_LAST_WAVE.into(),
    }
}

pub fn cpf4r7_competitor_contract_ready() -> bool {
    let st = cpf4r7_program_status();
    cpf4r7_signoff_fixture().is_some_and(|f| f.contract == CPF4R7_SIGNOFF_CONTRACT)
        && st.cpf4r_program_ready
        && st.program_parity_gate_ready
        && st.aggregates_r0_through_r6_ready
        && st.cpf4_3_bookmark_dnd_ready
        && st.cpf4_4_download_shelf_ready
        && st.real_competitor_r5_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf4r7_fixture_parses() {
        let f = cpf4r7_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF4R7_SIGNOFF_CONTRACT);
        assert!(f.aggregates_r0_through_r6);
        assert!(f.cpf4_3_bookmark_dnd);
        assert!(f.cpf4_4_download_shelf);
    }

    #[test]
    fn cpf4r7_program_gate() {
        crate::with_isolated_shell_test_env(|| {
            let st = cpf4r7_program_status();
            assert_eq!(st.cpf4r_phase_count, 7);
            assert!(cpf4r7_competitor_contract_ready());
            assert!(st.cpf4r_program_ready);
            assert!(st.cpf4_3_bookmark_dnd_ready);
            assert!(st.cpf4_4_download_shelf_ready);
            assert!(st.real_competitor_r5_ready);
        });
    }
}
