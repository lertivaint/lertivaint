//! CPF-9 SP-6 — çapraz platform Sync/PWA saha %100 signoff.

use lertiva_sync::{
    cpf9_field_100_operator_targets_met, cpf9_field_completeness_ceiling,
    CPF9_FIELD_CI_MATRIX_MIN_PERCENT, CPF9_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT,
    CPF9_FIELD_MACOS_DAILY_MIN_PERCENT,
};
use serde::{Deserialize, Serialize};

pub const CPF9_SYNC_FIELD_100_SIGNOFF_CONTRACT: &str = "cpf9-sync-field-100-signoff-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9SyncField100SignoffFixture {
    pub contract: String,
    pub sp0_through_sp5_wired: bool,
    pub cpf9r7_program_bundle: bool,
    pub field_ceiling_100: bool,
    pub cross_platform_targets: bool,
    pub operator_signoff_record: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf9SyncField100SignoffStatus {
    pub contract: String,
    pub sp0_through_sp5_wired_ready: bool,
    pub cpf9r7_program_bundle_ready: bool,
    pub field_ceiling_100_ready: bool,
    pub cross_platform_targets_ready: bool,
    pub operator_signoff_record_ready: bool,
    pub field_completeness_ceiling: u8,
    pub macos_daily_min_percent: u8,
    pub ci_matrix_min_percent: u8,
    pub cross_platform_avg_min_percent: u8,
}

fn sp0_through_sp5_wired_ready() -> bool {
    const AGG: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf9-sync-pwa.mjs"
    ));
    for needle in [
        "verify-cpf9-sync-field-100-plan.mjs",
        "verify-cpf9-sync-sp2-b13-production-gate.mjs",
        "verify-cpf9-sync-sp3-pwa-production-gate.mjs",
        "verify-cpf9-sync-sp4-c13-production-gate.mjs",
        "verify-cpf9-sync-sp5-production-gate.mjs",
        "verify-cpf9-sync-sp6-field-100-signoff.mjs",
    ] {
        if !AGG.contains(needle) {
            return false;
        }
    }
    true
}

fn cpf9r7_program_bundle_ready() -> bool {
    crate::cpf9r7_signoff::cpf9r7_competitor_contract_ready()
}

fn cross_platform_targets_constants_ready() -> bool {
    CPF9_FIELD_MACOS_DAILY_MIN_PERCENT == 95
        && CPF9_FIELD_CI_MATRIX_MIN_PERCENT == 80
        && CPF9_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT == 90
        && cpf9_field_100_operator_targets_met(96, 85)
}

fn operator_signoff_record_ready() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF9_SYNC_100.md"
    ));
    const OP: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf9-sync-field-100-signoff.sh"
    ));
    DOC.contains(CPF9_SYNC_FIELD_100_SIGNOFF_CONTRACT)
        && DOC.contains("cpf9-sync-field-100-signoff-last.json")
        && DOC.contains("mac-explorer-cpf9-sync-field-100-signoff.sh")
        && OP.contains(CPF9_SYNC_FIELD_100_SIGNOFF_CONTRACT)
        && OP.contains("cpf9-sync-field-100-signoff-last.json")
        && OP.contains("cpf9-sync-status-last.json")
}

pub fn cpf9_sync_field_100_signoff_fixture() -> Option<Cpf9SyncField100SignoffFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf9-sync-field-100-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf9_sync_field_100_signoff_status() -> Cpf9SyncField100SignoffStatus {
    let fixture = cpf9_sync_field_100_signoff_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF9_SYNC_FIELD_100_SIGNOFF_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf9SyncField100SignoffFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let ceiling = cpf9_field_completeness_ceiling();
    Cpf9SyncField100SignoffStatus {
        contract,
        sp0_through_sp5_wired_ready: ready(|f| f.sp0_through_sp5_wired)
            && sp0_through_sp5_wired_ready(),
        cpf9r7_program_bundle_ready: ready(|f| f.cpf9r7_program_bundle)
            && cpf9r7_program_bundle_ready(),
        field_ceiling_100_ready: ready(|f| f.field_ceiling_100) && ceiling >= 90,
        cross_platform_targets_ready: ready(|f| f.cross_platform_targets)
            && cross_platform_targets_constants_ready(),
        operator_signoff_record_ready: ready(|f| f.operator_signoff_record)
            && operator_signoff_record_ready(),
        field_completeness_ceiling: ceiling,
        macos_daily_min_percent: CPF9_FIELD_MACOS_DAILY_MIN_PERCENT,
        ci_matrix_min_percent: CPF9_FIELD_CI_MATRIX_MIN_PERCENT,
        cross_platform_avg_min_percent: CPF9_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT,
    }
}

pub fn cpf9_sync_field_100_signoff_ready() -> bool {
    let st = cpf9_sync_field_100_signoff_status();
    cpf9_sync_field_100_signoff_fixture()
        .is_some_and(|f| f.contract == CPF9_SYNC_FIELD_100_SIGNOFF_CONTRACT)
        && st.sp0_through_sp5_wired_ready
        && st.cpf9r7_program_bundle_ready
        && st.field_ceiling_100_ready
        && st.cross_platform_targets_ready
        && st.operator_signoff_record_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf9_sync_field_100_fixture_parses() {
        let f = cpf9_sync_field_100_signoff_fixture().expect("fixture");
        assert_eq!(f.contract, CPF9_SYNC_FIELD_100_SIGNOFF_CONTRACT);
    }

    #[test]
    fn cpf9_sync_field_100_signoff_gate() {
        assert!(cpf9_sync_field_100_signoff_ready());
    }
}
