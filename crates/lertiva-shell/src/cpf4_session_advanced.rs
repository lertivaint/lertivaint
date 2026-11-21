//! CPF-4 Chrome %100 W17 — persist + oturum telemetry (kill→restore golden, Mac opsiyonel smoke).

use crate::cpf4r3_session::{
    arm_session_watchdog, cpf4r3_session_telemetry, mark_clean_session_end,
    SESSION_CRASH_PRIOR_DIRTY_EVENT, SESSION_DIRTY_STAMP,
};
use crate::{config_base_dir, IntegrationHub, ShellState, DEFAULT_PROFILE_ID};
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

pub const CPF4_SHELL_CHROME_100_W17_CONTRACT: &str = "cpf4-shell-chrome-100-w17-v1";
pub const CPF4_SESSION_ADVANCED_PARITY_STAMP: &str = "chrome-session-advanced-v1";
pub const CPF4_SESSION_KILL_RESTORE_GOLDEN: &str = "persist_kill_restore";
pub const CPF4_SESSION_KILL_RESTORE_STAMP: &str = "cpf4-session-kill-restore-v1";
pub const SESSION_KILL_RESTORE_EVENT: &str = "kill-restore-golden-v1";
const KILL_RESTORE_STAMP_FILE: &str = "shell-kill-restore-smoke.ok";

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4SessionAdvancedStatus {
    pub contract: String,
    pub kill_restore_roundtrip_ready: bool,
    pub kill_telemetry_ready: bool,
    pub persist_reload_golden_ready: bool,
    pub mac_kill_restore_smoke_ready: bool,
}

pub fn cpf4_session_kill_restore_smoke_stamp_path() -> Option<PathBuf> {
    let base = config_base_dir().ok()?;
    Some(base.join("lertivaint").join(KILL_RESTORE_STAMP_FILE))
}

pub fn cpf4_session_kill_restore_smoke_stamp_valid() -> bool {
    if std::env::var("LERTIVAINT_SHELL_KILL_RESTORE_OK")
        .ok()
        .is_some_and(|v| v.trim() == CPF4_SESSION_KILL_RESTORE_STAMP)
    {
        return true;
    }
    let Some(path) = cpf4_session_kill_restore_smoke_stamp_path() else {
        return false;
    };
    fs::read_to_string(path)
        .ok()
        .is_some_and(|t| t.trim() == CPF4_SESSION_KILL_RESTORE_STAMP)
}

fn restore_env_var(key: &str, saved: Option<String>) {
    match saved {
        Some(v) => std::env::set_var(key, v),
        None => std::env::remove_var(key),
    }
}

/// W17 kill→restore testi scratch config kullanır; çıkışta HOME dahil ortamı geri yükler (W18+ gate kırılmasın).
struct KillRestoreEnvGuard {
    xdg_config_home: Option<String>,
    shell_state: Option<String>,
    home: Option<String>,
}

impl KillRestoreEnvGuard {
    fn engage(scratch: &std::path::Path, state_path: &std::path::Path) -> Self {
        let guard = Self {
            xdg_config_home: std::env::var("XDG_CONFIG_HOME").ok(),
            shell_state: std::env::var("LERTIVAINT_SHELL_STATE").ok(),
            home: std::env::var("HOME").ok(),
        };
        std::env::set_var("XDG_CONFIG_HOME", scratch);
        std::env::set_var("LERTIVAINT_SHELL_STATE", state_path);
        std::env::remove_var("HOME");
        guard
    }
}

impl Drop for KillRestoreEnvGuard {
    fn drop(&mut self) {
        restore_env_var("XDG_CONFIG_HOME", self.xdg_config_home.take());
        restore_env_var("LERTIVAINT_SHELL_STATE", self.shell_state.take());
        restore_env_var("HOME", self.home.take());
    }
}

fn run_kill_restore_roundtrip_body() -> bool {
    let scratch = std::env::temp_dir().join(format!("lertiva-w17-kill-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let _ = fs::create_dir_all(&scratch);

    let state_path = scratch.join("shell-state.json");
    let _env_guard = KillRestoreEnvGuard::engage(&scratch, &state_path);

    let hub = IntegrationHub::new();
    let mut shell = ShellState::new();
    if shell.navigate_active("https://example.com/").is_err() {
        let _ = fs::remove_dir_all(&scratch);
        return false;
    }
    if shell.new_tab("https://example.org/").is_err() {
        let _ = fs::remove_dir_all(&scratch);
        return false;
    }
    shell.persist_if_enabled();

    let arm0 = arm_session_watchdog(DEFAULT_PROFILE_ID);
    if arm0.prior_unclean_shutdown {
        let _ = fs::remove_dir_all(&scratch);
        return false;
    }

    let dirty = scratch.join("lertivaint").join("shell-session-dirty");
    if !dirty.is_file() {
        let _ = fs::remove_dir_all(&scratch);
        return false;
    }
    if fs::read_to_string(&dirty).ok().as_deref() != Some(SESSION_DIRTY_STAMP) {
        let _ = fs::remove_dir_all(&scratch);
        return false;
    }

    let loaded = ShellState::load_persisted_for_profile(hub, DEFAULT_PROFILE_ID);
    let telem = cpf4r3_session_telemetry(&loaded);
    let ok = loaded.session_unclean_shutdown
        && loaded.tabs.len() >= 2
        && telem.crash_event == SESSION_CRASH_PRIOR_DIRTY_EVENT
        && loaded
            .tabs
            .iter()
            .any(|t| t.display_location().contains("example.org"));

    mark_clean_session_end(DEFAULT_PROFILE_ID);
    let _ = fs::remove_dir_all(&scratch);
    ok
}

fn run_kill_restore_roundtrip_once() -> bool {
    use crate::SHELL_TEST_ENV_LOCK;
    use std::sync::TryLockError;

    // `with_isolated_shell_test_env` already holds this mutex; nested `.lock()` deadlocks.
    match SHELL_TEST_ENV_LOCK.try_lock() {
        Ok(_g) => run_kill_restore_roundtrip_body(),
        Err(TryLockError::WouldBlock) => run_kill_restore_roundtrip_body(),
        Err(TryLockError::Poisoned(_)) => false,
    }
}

static KILL_RESTORE_ROUNDTRIP: OnceLock<bool> = OnceLock::new();

/// Kill simülasyonu: persist → kirli bayrak → yeniden yükleme (Mac golden `persist_reload` + `persist_kill_restore`).
pub fn kill_restore_roundtrip_verified() -> bool {
    if let Some(ok) = KILL_RESTORE_ROUNDTRIP.get() {
        return *ok;
    }
    let ok = run_kill_restore_roundtrip_once();
    if ok {
        let _ = KILL_RESTORE_ROUNDTRIP.set(true);
    }
    ok
}

fn plan_w17_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF4_SHELL_CHROME_100.md"
    ));
    DOC.contains("verify-cpf4-shell-chrome-100-wave17.mjs") && DOC.contains("W17")
}

fn session_advanced_w17_css_ready() -> bool {
    const CSS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/product-premium.css"
    ));
    CSS.contains(".session-restore-restore")
        && CSS.contains(".session-kill-telemetry-chip")
        && CSS.contains("html[data-cpf4-shell-chrome-session-kill-restore-ready")
}

fn session_advanced_w17_js_ready() -> bool {
    const JS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    const MAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/main.js"
    ));
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    JS.contains("syncChromeShellChrome100W17Markers")
        && JS.contains("cpf4ShellChromeSessionAdvancedParityPercent")
        && JS.contains("initSessionRestoreRestoreCta")
        && JS.contains(CPF4_SHELL_CHROME_100_W17_CONTRACT)
        && MAIN.contains("shell_session_advanced_status")
        && HTML.contains("session-restore-banner-restore")
}

fn kill_restore_automation_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/session-kill-restore-smoke.mjs"
    ));
    SCRIPT.contains(CPF4_SESSION_KILL_RESTORE_STAMP)
        && SCRIPT.contains("w17_kill_restore_roundtrip")
}

pub fn cpf4_shell_chrome_100_w17_ready() -> bool {
    let _ = (
        CPF4_SHELL_CHROME_100_W17_CONTRACT,
        CPF4_SESSION_ADVANCED_PARITY_STAMP,
    );
    crate::cpf4_omnibox_advanced::cpf4_shell_chrome_100_w16_ready()
        && plan_w17_documented()
        && session_advanced_w17_css_ready()
        && session_advanced_w17_js_ready()
        && kill_restore_automation_script_ready()
        && kill_restore_roundtrip_verified()
        && crate::cpf4r3_competitor_contract_ready()
}

pub fn cpf4_session_advanced_status() -> Cpf4SessionAdvancedStatus {
    let roundtrip = kill_restore_roundtrip_verified();
    #[cfg(target_os = "macos")]
    let mac_ready = cpf4_session_kill_restore_smoke_stamp_valid() || roundtrip;
    #[cfg(not(target_os = "macos"))]
    let mac_ready = roundtrip;

    Cpf4SessionAdvancedStatus {
        contract: format!(
            "{}+{}",
            CPF4_SESSION_ADVANCED_PARITY_STAMP, SESSION_KILL_RESTORE_EVENT
        ),
        kill_restore_roundtrip_ready: roundtrip,
        kill_telemetry_ready: crate::cpf4r3_competitor_contract_ready(),
        persist_reload_golden_ready: roundtrip,
        mac_kill_restore_smoke_ready: mac_ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w17_kill_restore_roundtrip() {
        assert!(kill_restore_roundtrip_verified());
    }
}
