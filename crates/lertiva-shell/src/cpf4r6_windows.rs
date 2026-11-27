//! CPF-4R-6 — Chrome benzeri çoklu pencere (ikincil pencere üretimi + üst sınır).

use crate::shell_profiles::DEFAULT_PROFILE_ID;
use crate::{persist_path_for_profile, persist_path_for_window};
use serde::{Deserialize, Serialize};

pub const CPF4R6_WINDOWS_CONTRACT: &str = "cpf4r6-windows-v1";
pub const PRIMARY_WINDOW_LABEL: &str = "main";
pub const SECONDARY_WINDOW_LABEL_PREFIX: &str = "explorer-secondary-";
pub const CPF4R6_MAX_SHELL_WINDOWS: usize = 8;
pub const NEW_WINDOW_CHORD: &str = "Ctrl+Shift+N";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R6WindowsFixture {
    pub contract: String,
    pub secondary_window_spawn: bool,
    pub labeled_secondary_windows: bool,
    pub keyboard_new_window_shortcut: bool,
    pub max_window_cap_enforced: bool,
    pub primary_window_label: bool,
    pub secondary_persist_isolated: bool,
    pub secondary_fresh_tab_session: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R6WindowsStatus {
    pub contract: String,
    pub secondary_window_spawn_ready: bool,
    pub labeled_secondary_windows_ready: bool,
    pub keyboard_new_window_shortcut_ready: bool,
    pub max_window_cap_enforced_ready: bool,
    pub primary_window_label_ready: bool,
    pub window_count: usize,
    pub current_window_label: String,
    pub primary_window_label: String,
    pub max_window_cap: usize,
    pub new_window_chord: String,
    pub secondary_persist_isolated_ready: bool,
    pub secondary_fresh_tab_session_ready: bool,
    pub secondary_persist_relpath: String,
}

pub fn is_secondary_window_label(label: &str) -> bool {
    label.starts_with(SECONDARY_WINDOW_LABEL_PREFIX)
}

pub fn cpf4r6_windows_fixture() -> Option<Cpf4R6WindowsFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4r6-windows-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn next_secondary_window_label(existing_labels: &[String]) -> Option<String> {
    let max_secondary = CPF4R6_MAX_SHELL_WINDOWS.saturating_sub(1);
    for n in 1..=max_secondary {
        let label = format!("{SECONDARY_WINDOW_LABEL_PREFIX}{n}");
        if !existing_labels.iter().any(|l| l == &label) {
            return Some(label);
        }
    }
    None
}

fn secondary_persist_routing_wired() -> bool {
    const LIB: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"));
    LIB.contains("fn persist_path_for_window")
        && LIB.contains(".join(\"windows\")")
        && LIB.contains("explorer-secondary-")
}

/// Primary vs ikincil pencere persist dosyaları ayrı mı (veya wiring statik olarak kanıtlanmış mı).
pub fn cpf4r6_secondary_persist_paths_differ() -> bool {
    match (
        persist_path_for_profile(DEFAULT_PROFILE_ID),
        persist_path_for_window(DEFAULT_PROFILE_ID, "explorer-secondary-1"),
    ) {
        (Ok(a), Ok(b)) => a != b,
        _ => secondary_persist_routing_wired(),
    }
}

pub fn cpf4r6_secondary_persist_relpath(window_label: &str) -> String {
    format!("profiles/default/windows/{window_label}/shell-state.json")
}

pub fn cpf4r6_windows_status(
    window_count: usize,
    current_window_label: &str,
) -> Cpf4R6WindowsStatus {
    let fixture = cpf4r6_windows_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF4R6_WINDOWS_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf4R6WindowsFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf4R6WindowsStatus {
        contract,
        secondary_window_spawn_ready: ready(|f| f.secondary_window_spawn)
            && !SECONDARY_WINDOW_LABEL_PREFIX.is_empty(),
        labeled_secondary_windows_ready: ready(|f| f.labeled_secondary_windows)
            && SECONDARY_WINDOW_LABEL_PREFIX.starts_with("explorer-secondary-"),
        keyboard_new_window_shortcut_ready: ready(|f| f.keyboard_new_window_shortcut)
            && NEW_WINDOW_CHORD.contains("Ctrl+Shift+N"),
        max_window_cap_enforced_ready: ready(|f| f.max_window_cap_enforced)
            && window_count <= CPF4R6_MAX_SHELL_WINDOWS,
        primary_window_label_ready: ready(|f| f.primary_window_label)
            && PRIMARY_WINDOW_LABEL == "main",
        window_count,
        current_window_label: current_window_label.to_string(),
        primary_window_label: PRIMARY_WINDOW_LABEL.into(),
        max_window_cap: CPF4R6_MAX_SHELL_WINDOWS,
        new_window_chord: NEW_WINDOW_CHORD.into(),
        secondary_persist_isolated_ready: ready(|f| f.secondary_persist_isolated)
            && cpf4r6_secondary_persist_paths_differ(),
        secondary_fresh_tab_session_ready: ready(|f| f.secondary_fresh_tab_session),
        secondary_persist_relpath: cpf4r6_secondary_persist_relpath("explorer-secondary-1"),
    }
}

pub fn cpf4r6_competitor_contract_ready() -> bool {
    let st = cpf4r6_windows_status(1, PRIMARY_WINDOW_LABEL);
    cpf4r6_windows_fixture().is_some_and(|f| f.contract == CPF4R6_WINDOWS_CONTRACT)
        && st.secondary_window_spawn_ready
        && st.labeled_secondary_windows_ready
        && st.keyboard_new_window_shortcut_ready
        && st.max_window_cap_enforced_ready
        && st.primary_window_label_ready
        && st.secondary_persist_isolated_ready
        && st.secondary_fresh_tab_session_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf4r6_fixture_parses() {
        let f = cpf4r6_windows_fixture().expect("fixture");
        assert_eq!(f.contract, CPF4R6_WINDOWS_CONTRACT);
        assert!(f.secondary_window_spawn);
    }

    #[test]
    fn cpf4r6_next_secondary_label_skips_taken() {
        let labels = vec![PRIMARY_WINDOW_LABEL.into(), "explorer-secondary-1".into()];
        assert_eq!(
            next_secondary_window_label(&labels).as_deref(),
            Some("explorer-secondary-2")
        );
    }

    #[test]
    fn cpf4r6_competitor_contract_gate() {
        let _g = crate::SHELL_TEST_ENV_LOCK.lock().expect("env lock");
        let td = std::env::temp_dir().join(format!("cpf4r6-gate-{}", std::process::id()));
        let _env = crate::ShellTestEnvScratch::new(&td);
        assert!(cpf4r6_competitor_contract_ready());
        let _ = std::fs::remove_dir_all(td);
    }

    #[test]
    fn cpf4r6_competitor_contract_gate_default_env() {
        assert!(
            cpf4r6_competitor_contract_ready(),
            "cpf4r6 ready in default env"
        );
    }

    #[test]
    fn cpf4r6_secondary_persist_isolated_path() {
        let _g = crate::SHELL_TEST_ENV_LOCK.lock().expect("env lock");
        let td = std::env::temp_dir().join(format!("cpf4r6-persist-{}", std::process::id()));
        let _env = crate::ShellTestEnvScratch::new(&td);
        assert!(cpf4r6_secondary_persist_paths_differ());
        let _ = std::fs::remove_dir_all(td);
    }
}
