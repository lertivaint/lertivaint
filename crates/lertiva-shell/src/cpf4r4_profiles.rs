//! CPF-4R-4 — profil derinliği: dizin izolasyonu, kayıt defteri, başlangıç modu.

use crate::shell_profiles::{ShellProfileRegistry, DEFAULT_PROFILE_ID};
use crate::shell_settings::ShellStartupMode;
use crate::{persist_path_for_profile, ShellState};
use serde::{Deserialize, Serialize};

pub const CPF4R4_PROFILES_CONTRACT: &str = "cpf4r4-profiles-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R4ProfilesFixture {
    pub contract: String,
    pub profile_directory_isolation: bool,
    pub registry_persistence: bool,
    pub per_profile_shell_state: bool,
    pub startup_mode_in_settings: bool,
    pub profile_switch_reload: bool,
    pub toolbar_profile_badge: bool,
    pub settings_search_filter: bool,
    pub settings_security_hub_unified: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R4ProfilesStatus {
    pub contract: String,
    pub profile_directory_isolation_ready: bool,
    pub registry_persistence_ready: bool,
    pub per_profile_shell_state_ready: bool,
    pub startup_mode_persistence_ready: bool,
    pub profile_switch_reload_ready: bool,
    pub toolbar_profile_badge_ready: bool,
    pub settings_search_ready: bool,
    pub settings_security_hub_ready: bool,
    pub active_profile_id: String,
    pub profile_count: usize,
    pub startup_mode: String,
    pub active_profile_persist_relpath: Option<String>,
}

pub fn cpf4r4_profiles_fixture() -> Option<Cpf4R4ProfilesFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4r4-profiles-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn profile_persist_relative_suffix(profile_id: &str) -> Option<String> {
    persist_path_for_profile(profile_id).ok().map(|p| {
        p.components()
            .rev()
            .take(3)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/")
    })
}

fn settings_search_ui_documented() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    HTML.contains("settings-search-input") && HTML.contains("shell-settings-search-wrap")
}

fn settings_security_hub_unified_documented() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    const CHROME: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    HTML.contains("settings-site-permissions-rows")
        && HTML.contains("shell-settings-privacy-group")
        && CHROME.contains("applySettingsSearchFilter")
}

pub fn profile_directory_isolation_ok() -> bool {
    let default_path = persist_path_for_profile(DEFAULT_PROFILE_ID).ok();
    let work_path = persist_path_for_profile("work").ok();
    match (default_path, work_path) {
        (Some(d), Some(w)) => {
            let ds = d.to_string_lossy();
            let ws = w.to_string_lossy();
            ds.contains("lertivaint")
                && ws.contains("profiles")
                && ws.contains("work")
                && ws.contains("shell-state.json")
                && ds != ws
        }
        _ => false,
    }
}

fn startup_mode_name(mode: ShellStartupMode) -> &'static str {
    match mode {
        ShellStartupMode::RestoreLastSession => "restore_last_session",
        ShellStartupMode::OpenHomepage => "open_homepage",
    }
}

pub fn cpf4r4_profiles_status(
    shell: &ShellState,
    registry: &ShellProfileRegistry,
) -> Cpf4R4ProfilesStatus {
    let fixture = cpf4r4_profiles_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF4R4_PROFILES_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf4R4ProfilesFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf4R4ProfilesStatus {
        contract,
        profile_directory_isolation_ready: ready(|f| f.profile_directory_isolation)
            && profile_directory_isolation_ok(),
        registry_persistence_ready: ready(|f| f.registry_persistence),
        per_profile_shell_state_ready: ready(|f| f.per_profile_shell_state),
        startup_mode_persistence_ready: ready(|f| f.startup_mode_in_settings),
        profile_switch_reload_ready: ready(|f| f.profile_switch_reload),
        toolbar_profile_badge_ready: ready(|f| f.toolbar_profile_badge),
        settings_search_ready: ready(|f| f.settings_search_filter)
            && settings_search_ui_documented(),
        settings_security_hub_ready: ready(|f| f.settings_security_hub_unified)
            && settings_security_hub_unified_documented(),
        active_profile_id: shell.profile_id.clone(),
        profile_count: registry.profiles.len(),
        startup_mode: startup_mode_name(shell.shell_settings().startup_mode).into(),
        active_profile_persist_relpath: profile_persist_relative_suffix(&shell.profile_id),
    }
}

pub fn cpf4r4_competitor_contract_ready() -> bool {
    let shell = ShellState::default();
    let registry = ShellProfileRegistry::default();
    let st = cpf4r4_profiles_status(&shell, &registry);
    cpf4r4_profiles_fixture().is_some_and(|f| f.contract == CPF4R4_PROFILES_CONTRACT)
        && st.profile_directory_isolation_ready
        && st.registry_persistence_ready
        && st.per_profile_shell_state_ready
        && st.startup_mode_persistence_ready
        && st.profile_switch_reload_ready
        && st.toolbar_profile_badge_ready
        && st.settings_search_ready
        && st.settings_security_hub_ready
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SHELL_TEST_ENV_LOCK;
    use std::fs;
    use std::path::PathBuf;

    fn test_scratch_dir(name: &str) -> PathBuf {
        let base =
            std::env::temp_dir().join(format!("lertivaint-cpf4r4-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("scratch dir");
        base
    }

    #[test]
    fn cpf4r4_fixture_parses() {
        let f = cpf4r4_profiles_fixture().expect("fixture");
        assert_eq!(f.contract, CPF4R4_PROFILES_CONTRACT);
        assert!(f.profile_directory_isolation);
        assert!(f.startup_mode_in_settings);
    }

    #[test]
    fn cpf4r4_persist_paths_isolated() {
        let _g = SHELL_TEST_ENV_LOCK.lock().expect("env lock");
        let td = test_scratch_dir("xdg");
        std::env::set_var("XDG_CONFIG_HOME", &td);
        std::env::remove_var("HOME");
        std::env::remove_var("LERTIVAINT_SHELL_STATE");
        assert!(profile_directory_isolation_ok());
        let suffix = profile_persist_relative_suffix("work").expect("work path");
        assert!(suffix.contains("profiles/work/shell-state.json"));
        std::env::remove_var("XDG_CONFIG_HOME");
        let _ = fs::remove_dir_all(td);
    }

    #[test]
    fn cpf4r4_competitor_contract_gate() {
        let _g = SHELL_TEST_ENV_LOCK.lock().expect("env lock");
        let td = test_scratch_dir("gate");
        std::env::set_var("XDG_CONFIG_HOME", &td);
        std::env::remove_var("HOME");
        std::env::remove_var("LERTIVAINT_SHELL_STATE");
        assert!(cpf4r4_competitor_contract_ready());
        std::env::remove_var("XDG_CONFIG_HOME");
        let _ = fs::remove_dir_all(td);
    }
}
