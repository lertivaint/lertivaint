//! CPF-4R-0 — Mac günlük sürücü golden akış sözleşmesi (kontrat; Mac smoke ayrı).

use crate::{config_base_dir, ShellState};
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

pub const CPF4R0_DAILY_CONTRACT: &str = "cpf4r0-daily-v1";
pub const CPF4R0_MAC_SMOKE_STAMP: &str = "cpf4r0-daily-v1";
pub const CPF4R0_GOLDEN_EIGHT_STAMP: &str = "cpf4r0-golden-eight-v1";
pub const CPF4R0_MULTI_WINDOW_GOLDEN_STAMP: &str = "cpf4r6-resmoke-v1";
pub const CPF4R0_GOLDEN_FLOW_MIN: usize = 8;

/// Golden akış kimlikleri — operatör checklist ile hizalı.
pub const CPF4R0_GOLDEN_FLOWS: &[&str] = &[
    "ntp",
    "nav_https",
    "tab_new_close",
    "persist_reload",
    "omnibox_nav",
    "history_back_forward",
    "download_shelf",
    "multi_window",
];

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R0DailyDriverFixture {
    pub contract: String,
    pub golden_flows: Vec<String>,
    pub golden_flow_min: usize,
    pub mac_smoke_stamp: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cpf4R0DailyDriverStatus {
    pub contract: String,
    pub golden_flows: Vec<String>,
    pub contract_ready: bool,
    pub mac_smoke_ready: bool,
}

pub fn cpf4r0_daily_driver_fixture() -> Option<Cpf4R0DailyDriverFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4r0-daily-driver-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf4r0_mac_smoke_stamp_path() -> Option<PathBuf> {
    let base = config_base_dir().ok()?;
    Some(base.join("lertivaint").join("shell-daily-smoke.ok"))
}

pub fn cpf4r0_multi_window_golden_stamp_path() -> Option<PathBuf> {
    let base = config_base_dir().ok()?;
    Some(base.join("lertivaint").join("shell-multi-window-golden.ok"))
}

pub fn cpf4r0_multi_window_golden_stamp_valid() -> bool {
    if let Ok(env) = std::env::var("LERTIVAINT_SHELL_MULTI_WINDOW_SMOKE_OK") {
        if env.trim() == CPF4R0_MULTI_WINDOW_GOLDEN_STAMP {
            return true;
        }
    }
    let Some(path) = cpf4r0_multi_window_golden_stamp_path() else {
        return false;
    };
    fs::read_to_string(path)
        .ok()
        .is_some_and(|t| t.trim() == CPF4R0_MULTI_WINDOW_GOLDEN_STAMP)
}

pub fn cpf4r0_mac_smoke_stamp_valid() -> bool {
    if let Ok(env) = std::env::var("LERTIVAINT_SHELL_DAILY_SMOKE_OK") {
        if env.trim() == CPF4R0_MAC_SMOKE_STAMP {
            return true;
        }
    }
    let Some(path) = cpf4r0_mac_smoke_stamp_path() else {
        return false;
    };
    fs::read_to_string(path)
        .ok()
        .is_some_and(|t| t.trim() == CPF4R0_MAC_SMOKE_STAMP)
}

pub fn cpf4r0_daily_driver_status(shell: &ShellState) -> Cpf4R0DailyDriverStatus {
    let snap = shell.session_restore_snapshot();
    let flows: Vec<String> = CPF4R0_GOLDEN_FLOWS
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    let contract_ready = snap.tab_count >= 1
        && snap.persist_version >= 39
        && !snap.profile_id.is_empty()
        && flows.len() >= CPF4R0_GOLDEN_FLOW_MIN
        && shell
            .tabs
            .iter()
            .any(|t| matches!(t.kind, crate::TabKind::Web(_)));
    Cpf4R0DailyDriverStatus {
        contract: CPF4R0_DAILY_CONTRACT.into(),
        golden_flows: flows,
        contract_ready,
        mac_smoke_ready: contract_ready && cpf4r0_mac_smoke_stamp_valid(),
    }
}

pub fn cpf4r0_competitor_contract_ready() -> bool {
    cpf4r0_daily_driver_fixture().is_some_and(|f| {
        f.contract == CPF4R0_DAILY_CONTRACT
            && f.golden_flows.len() >= CPF4R0_GOLDEN_FLOW_MIN
            && f.mac_smoke_stamp == CPF4R0_MAC_SMOKE_STAMP
    })
}

pub fn cpf4r0_golden_eight_contract_extended() -> bool {
    const FIXTURE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4r0-golden-eight-fixture.json"
    ));
    FIXTURE.contains(CPF4R0_GOLDEN_EIGHT_STAMP)
        && FIXTURE.contains("golden_eight_automation_percent")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf4r0_fixture_parses() {
        let f = cpf4r0_daily_driver_fixture().expect("fixture");
        assert_eq!(f.contract, CPF4R0_DAILY_CONTRACT);
        assert!(f.golden_flows.len() >= CPF4R0_GOLDEN_FLOW_MIN);
    }

    #[test]
    fn cpf4r0_contract_ready_default_shell() {
        let shell = ShellState::default();
        let st = cpf4r0_daily_driver_status(&shell);
        assert_eq!(st.contract, CPF4R0_DAILY_CONTRACT);
        assert!(st.contract_ready);
        assert_eq!(st.golden_flows.len(), CPF4R0_GOLDEN_FLOW_MIN);
    }

    #[test]
    fn cpf4r0_competitor_contract_gate() {
        assert!(cpf4r0_competitor_contract_ready());
    }
}
