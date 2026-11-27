//! CPF-5 SF-6 / R8 — çapraz platform saha %100 signoff.

use lertiva_core::sandbox::{
    cpf5_field_completeness_ceiling, CPF5_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT,
    CPF5_FIELD_LINUX_MIN_PERCENT, CPF5_FIELD_MACOS_DAILY_MIN_PERCENT,
    CPF5_FIELD_WINDOWS_MIN_PERCENT,
};
use serde::{Deserialize, Serialize};

pub const CPF5_SANDBOX_FIELD_100_SIGNOFF_CONTRACT: &str = "cpf5-sandbox-field-100-signoff-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxSf6Field100Fixture {
    pub contract: String,
    pub sdl_ci_blocking: bool,
    pub sf0_through_sf5_wired: bool,
    pub field_ceiling_100: bool,
    pub cross_platform_targets: bool,
    pub operator_signoff_record: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxSf6Field100Status {
    pub contract: String,
    pub sdl_ci_blocking_ready: bool,
    pub sf0_through_sf5_wired_ready: bool,
    pub field_ceiling_100_ready: bool,
    pub cross_platform_targets_ready: bool,
    pub operator_signoff_record_ready: bool,
    pub field_completeness_ceiling: u8,
    pub macos_daily_min_percent: u8,
    pub linux_min_percent: u8,
    pub windows_min_percent: u8,
    pub cross_platform_avg_min_percent: u8,
}

fn sdl_ci_blocking_ready() -> bool {
    const CHECK: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.github/workflows/check.yml"
    ));
    const SF6: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf5-sandbox-sf6-field-100-signoff.mjs"
    ));
    CHECK.contains("verify-cpf5-sandbox-sf6-field-100-signoff.mjs")
        && SF6.contains("verify-cpf5r4-sdl-release.mjs")
}

fn sf0_through_sf5_wired_ready() -> bool {
    const SEC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf5-sandbox-security.mjs"
    ));
    for needle in [
        "verify-cpf5-sandbox-field-100-plan.mjs",
        "verify-cpf5-sandbox-sf2-macos-production.mjs",
        "verify-cpf5-sandbox-sf3-linux-seccomp.mjs",
        "verify-cpf5-sandbox-sf4-windows-job.mjs",
        "verify-cpf5-sandbox-sf5-cef-helper-release.mjs",
    ] {
        if !SEC.contains(needle) {
            return false;
        }
    }
    true
}

fn cross_platform_targets_constants_ready() -> bool {
    CPF5_FIELD_MACOS_DAILY_MIN_PERCENT == 95
        && CPF5_FIELD_LINUX_MIN_PERCENT == 95
        && CPF5_FIELD_WINDOWS_MIN_PERCENT == 80
        && CPF5_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT == 95
}

fn operator_signoff_record_ready() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF5_SANDBOX_100.md"
    ));
    const OP: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf5-sandbox-field-100-signoff.sh"
    ));
    DOC.contains(CPF5_SANDBOX_FIELD_100_SIGNOFF_CONTRACT)
        && DOC.contains("cpf5-sandbox-field-100-signoff-last.json")
        && DOC.contains("mac-explorer-cpf5-sandbox-field-100-signoff.sh")
        && OP.contains(CPF5_SANDBOX_FIELD_100_SIGNOFF_CONTRACT)
        && OP.contains("cpf5-sandbox-field-100-signoff-last.json")
}

pub fn cpf5_sandbox_sf6_field_100_fixture() -> Option<Cpf5SandboxSf6Field100Fixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5-sandbox-field-100-signoff-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf5_sandbox_sf6_field_100_status() -> Cpf5SandboxSf6Field100Status {
    let fixture = cpf5_sandbox_sf6_field_100_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5_SANDBOX_FIELD_100_SIGNOFF_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf5SandboxSf6Field100Fixture) -> bool| fixture.as_ref().is_some_and(flag);
    let ceiling = cpf5_field_completeness_ceiling();
    Cpf5SandboxSf6Field100Status {
        contract,
        sdl_ci_blocking_ready: ready(|f| f.sdl_ci_blocking) && sdl_ci_blocking_ready(),
        sf0_through_sf5_wired_ready: ready(|f| f.sf0_through_sf5_wired)
            && sf0_through_sf5_wired_ready(),
        field_ceiling_100_ready: ready(|f| f.field_ceiling_100) && ceiling == 100,
        cross_platform_targets_ready: ready(|f| f.cross_platform_targets)
            && cross_platform_targets_constants_ready(),
        operator_signoff_record_ready: ready(|f| f.operator_signoff_record)
            && operator_signoff_record_ready(),
        field_completeness_ceiling: ceiling,
        macos_daily_min_percent: CPF5_FIELD_MACOS_DAILY_MIN_PERCENT,
        linux_min_percent: CPF5_FIELD_LINUX_MIN_PERCENT,
        windows_min_percent: CPF5_FIELD_WINDOWS_MIN_PERCENT,
        cross_platform_avg_min_percent: CPF5_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT,
    }
}

pub fn cpf5_sandbox_sf6_field_100_ready() -> bool {
    let st = cpf5_sandbox_sf6_field_100_status();
    cpf5_sandbox_sf6_field_100_fixture()
        .is_some_and(|f| f.contract == CPF5_SANDBOX_FIELD_100_SIGNOFF_CONTRACT)
        && st.sdl_ci_blocking_ready
        && st.sf0_through_sf5_wired_ready
        && st.field_ceiling_100_ready
        && st.cross_platform_targets_ready
        && st.operator_signoff_record_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5_sandbox_sf6_fixture_parses() {
        let f = cpf5_sandbox_sf6_field_100_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5_SANDBOX_FIELD_100_SIGNOFF_CONTRACT);
    }

    #[test]
    fn cpf5_sandbox_sf6_field_100_gate() {
        assert!(cpf5_sandbox_sf6_field_100_ready());
    }
}
