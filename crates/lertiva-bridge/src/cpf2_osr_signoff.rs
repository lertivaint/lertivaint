//! CPF-2R-10 — OSR → GPU program kapanışı (R-0…R-9 + C5/P100).

use serde::Deserialize;

pub const CPF2_OSR_PROGRAM_COMPLETE_CONTRACT: &str = "cpf2-osr-program-complete-v1";
/// CPF-2 R-6 çoklu sekme LVOS (CPF-3 R-7 ile köprü).
pub const CPF2_OSR_MULTI_TAB_LVOS_CONTRACT: &str = "cpf2-osr-multi-tab-lvos-v1";
pub const CPF3_FLUIDITY_TAB_SYNC_BRIDGE_CONTRACT: &str = "cpf3-fluidity-tab-sync-v1";
/// R-0…R-9 dalga verify zinciri (R-10 bu kapı).
pub const CPF2_OSR_PROGRAM_PHASES: usize = 10;
pub const CPF2_OSR_P100_PARITY_PERCENT: u8 = 100;
pub const CPF2_OSR_PLATFORM_ROSTER_PERCENT: u8 = 100;
pub const CPF2_OSR_CHAIN_CONTRACT_PERCENT: u8 = 100;
pub const CPF2_OSR_FELT_CHAIN_TARGET_PERCENT: u8 = 98;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf2OsrProgramCompleteFixture {
    pub contract: String,
    pub aggregates_r0_through_r9: bool,
    pub program_complete_gate: bool,
    pub c5_osr_competitor: bool,
    pub p100_parity_percent: u8,
    pub platform_roster_percent: u8,
    pub chain_contract_percent: u8,
    pub felt_chain_target_percent: u8,
    pub cpf2_osr_multi_tab_lvos_contract: String,
    pub cpf3_fluidity_tab_sync_bridge_contract: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cpf2OsrProgramStatus {
    pub contract: String,
    pub program_complete_ready: bool,
    pub aggregates_r0_through_r9_ready: bool,
    pub c5_osr_competitor_ready: bool,
    pub p100_parity_percent: u8,
    pub platform_roster_percent: u8,
    pub chain_contract_percent: u8,
    pub felt_chain_target_percent: u8,
    pub cpf2_osr_program_ready: bool,
    pub cpf2_osr_phase_count: usize,
    pub multi_tab_fluidity_bridge_ready: bool,
    pub cpf2_osr_multi_tab_lvos_contract: String,
    pub cpf3_fluidity_tab_sync_bridge_contract: String,
}

pub fn cpf2_osr_program_complete_fixture() -> Option<Cpf2OsrProgramCompleteFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/osr/cpf2-osr-program-complete-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn osr_plan_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF2_OSR_GPU_100.md"
    ));
    DOC.contains("verify-cpf2-osr-100-program-complete.mjs")
        && DOC.contains("verify-cpf2-osr-100-r9.mjs")
        && DOC.contains("data-cpf2-osr-p100-parity-percent")
        && DOC.contains(CPF2_OSR_MULTI_TAB_LVOS_CONTRACT)
        && DOC.contains("data-cpf2-osr-multi-tab-lvos-contract")
}

fn program_complete_script_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf2-osr-100-program-complete.mjs"
    ));
    SCRIPT.contains("verify-c5-osr-competitor.mjs")
        && SCRIPT.contains("verify-osr-p100-parity-signoff.mjs")
        && SCRIPT.contains(CPF3_FLUIDITY_TAB_SYNC_BRIDGE_CONTRACT)
        && SCRIPT.contains("verify-cpf2-cpf3-tab-sync-bridge.mjs")
}

fn c5_osr_competitor_documented() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-c5-osr-competitor.mjs"
    ));
    SCRIPT.contains("verify-b5-osr-product.mjs")
        && SCRIPT.contains("verify-product-finish-pf04-osr-platforms.mjs")
}

fn main_js_multi_tab_fluidity_bridge_ready() -> bool {
    const MAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/main.js"
    ));
    MAIN.contains(CPF2_OSR_MULTI_TAB_LVOS_CONTRACT)
        && MAIN.contains(CPF3_FLUIDITY_TAB_SYNC_BRIDGE_CONTRACT)
        && MAIN.contains("discardStaleOsrLayoutForTab")
        && MAIN.contains("stopCpf3OsrLiveFrameRaf")
        && MAIN.contains("renderMatchesActiveShellTab")
}

fn multi_tab_fluidity_fixture_valid(fx: &Cpf2OsrProgramCompleteFixture) -> bool {
    fx.cpf2_osr_multi_tab_lvos_contract == CPF2_OSR_MULTI_TAB_LVOS_CONTRACT
        && fx.cpf3_fluidity_tab_sync_bridge_contract == CPF3_FLUIDITY_TAB_SYNC_BRIDGE_CONTRACT
}

pub fn cpf2_osr_program_complete_ready() -> bool {
    let Some(fx) = cpf2_osr_program_complete_fixture() else {
        return false;
    };
    fx.contract == CPF2_OSR_PROGRAM_COMPLETE_CONTRACT
        && fx.aggregates_r0_through_r9
        && fx.program_complete_gate
        && fx.c5_osr_competitor
        && fx.p100_parity_percent == CPF2_OSR_P100_PARITY_PERCENT
        && fx.platform_roster_percent == CPF2_OSR_PLATFORM_ROSTER_PERCENT
        && fx.chain_contract_percent == CPF2_OSR_CHAIN_CONTRACT_PERCENT
        && fx.felt_chain_target_percent == CPF2_OSR_FELT_CHAIN_TARGET_PERCENT
        && multi_tab_fluidity_fixture_valid(&fx)
        && osr_plan_documented()
        && program_complete_script_documented()
        && c5_osr_competitor_documented()
        && main_js_multi_tab_fluidity_bridge_ready()
}

pub fn cpf2_osr_program_status() -> Cpf2OsrProgramStatus {
    let fixture = cpf2_osr_program_complete_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF2_OSR_PROGRAM_COMPLETE_CONTRACT.to_string());
    let aggregates_r0_through_r9_ready =
        fixture.as_ref().is_some_and(|f| f.aggregates_r0_through_r9) && osr_plan_documented();
    let c5_osr_competitor_ready =
        fixture.as_ref().is_some_and(|f| f.c5_osr_competitor) && c5_osr_competitor_documented();
    let program_complete_ready = cpf2_osr_program_complete_ready();
    let p100_parity_percent = fixture.as_ref().map(|f| f.p100_parity_percent).unwrap_or(0);
    let platform_roster_percent = fixture
        .as_ref()
        .map(|f| f.platform_roster_percent)
        .unwrap_or(0);
    let chain_contract_percent = fixture
        .as_ref()
        .map(|f| f.chain_contract_percent)
        .unwrap_or(0);
    let felt_chain_target_percent = fixture
        .as_ref()
        .map(|f| f.felt_chain_target_percent)
        .unwrap_or(0);
    let multi_tab_fluidity_bridge_ready = fixture.as_ref().is_some_and(multi_tab_fluidity_fixture_valid)
        && main_js_multi_tab_fluidity_bridge_ready();
    let cpf2_osr_program_ready = program_complete_ready
        && aggregates_r0_through_r9_ready
        && c5_osr_competitor_ready
        && multi_tab_fluidity_bridge_ready;
    Cpf2OsrProgramStatus {
        contract,
        program_complete_ready,
        aggregates_r0_through_r9_ready,
        c5_osr_competitor_ready,
        p100_parity_percent,
        platform_roster_percent,
        chain_contract_percent,
        felt_chain_target_percent,
        cpf2_osr_program_ready,
        cpf2_osr_phase_count: CPF2_OSR_PROGRAM_PHASES,
        multi_tab_fluidity_bridge_ready,
        cpf2_osr_multi_tab_lvos_contract: CPF2_OSR_MULTI_TAB_LVOS_CONTRACT.to_string(),
        cpf3_fluidity_tab_sync_bridge_contract: CPF3_FLUIDITY_TAB_SYNC_BRIDGE_CONTRACT.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn osr_competitor_gate() {
        assert!(cpf2_osr_program_complete_ready());
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/CPF2_OSR_GPU_100.md").is_file());
        assert!(root
            .join("scripts/verify-cpf2-osr-100-program-complete.mjs")
            .is_file());
        for (wave, script) in [
            ("r0", "verify-cpf2-osr-100-r0.mjs"),
            ("r1", "verify-cpf2-osr-100-r1.mjs"),
            ("r2", "verify-cpf2-osr-100-r2.mjs"),
            ("r3", "verify-cpf2-osr-100-r3.mjs"),
            ("r4", "verify-cpf2-osr-100-r4.mjs"),
            ("r5", "verify-cpf2-osr-100-r5.mjs"),
            ("r6", "verify-cpf2-osr-100-r6.mjs"),
            ("r7", "verify-cpf2-osr-100-r7.mjs"),
            ("r8", "verify-cpf2-osr-100-r8.mjs"),
            ("r9", "verify-cpf2-osr-100-r9.mjs"),
        ] {
            assert!(
                root.join(format!("scripts/{script}")).is_file(),
                "missing wave {wave}"
            );
        }
        let st = cpf2_osr_program_status();
        assert_eq!(st.p100_parity_percent, 100);
        assert_eq!(st.platform_roster_percent, 100);
        assert_eq!(st.chain_contract_percent, 100);
        assert!(st.cpf2_osr_program_ready);
        assert!(st.multi_tab_fluidity_bridge_ready);
    }
}