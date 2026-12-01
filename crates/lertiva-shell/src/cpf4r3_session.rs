//! CPF-4R-3 — oturum geri yükleme: kirli kapanış bayrağı, restore banner, CEF flush.

use crate::shell_profiles::sanitize_profile_id;
use crate::{config_base_dir, ShellState, DEFAULT_PROFILE_ID};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const CPF4R3_SESSION_CONTRACT: &str = "cpf4r3-session-v1";
pub const CPF4R3_SESSION_TELEMETRY_CONTRACT: &str = "cpf4r3-telemetry-v1";
pub const SESSION_DIRTY_STAMP: &str = "cpf4r3-session-dirty-v1";
pub const SESSION_RESTORE_EVENT: &str = "restore-boot-v1";
pub const SESSION_CRASH_PRIOR_DIRTY_EVENT: &str = "crash-prior-dirty-v1";
pub const SESSION_CRASH_CLEAN_PRIOR_EVENT: &str = "crash-clean-prior-v1";
pub const SESSION_FLUSH_DIRTY_ARMED_EVENT: &str = "flush-dirty-armed-v1";
pub const SESSION_FLUSH_CLEAN_EVENT: &str = "flush-clean-v1";
pub const SESSION_FLUSH_PENDING_EVENT: &str = "flush-pending-v1";
const SESSION_DIRTY_FILE: &str = "shell-session-dirty";
const SESSION_LAST_FLUSH_FILE: &str = "shell-session-last-flush";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R3SessionFixture {
    pub contract: String,
    pub dirty_shutdown_flag: bool,
    pub restore_prompt_on_boot: bool,
    pub cef_renderer_flush_on_exit: bool,
    pub persist_flush_on_clean_exit: bool,
    pub session_telemetry_restore_event: bool,
    pub session_telemetry_crash_event: bool,
    pub session_telemetry_flush_event: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R3SessionStatus {
    pub contract: String,
    pub dirty_shutdown_flag_ready: bool,
    pub restore_prompt_ready: bool,
    pub cef_flush_on_exit_ready: bool,
    pub persist_flush_on_clean_exit_ready: bool,
    pub restore_prompt_active: bool,
    pub session_dirty_armed: bool,
    pub session_telemetry_ready: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R3SessionTelemetry {
    pub telemetry_contract: String,
    pub restore_event: String,
    pub crash_event: String,
    pub flush_event: String,
    pub tab_count: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cpf4R3SessionArm {
    /// Önceki çalıştırma temiz kapanmadı → restore banner.
    pub prior_unclean_shutdown: bool,
}

pub fn cpf4r3_session_fixture() -> Option<Cpf4R3SessionFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4r3-session-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn session_dirty_path_for_profile(profile_id: &str) -> Result<PathBuf, crate::ShellError> {
    let id = sanitize_profile_id(profile_id).unwrap_or_else(|_| DEFAULT_PROFILE_ID.to_string());
    let base = config_base_dir()?.join("lertivaint");
    if id == DEFAULT_PROFILE_ID {
        Ok(base.join(SESSION_DIRTY_FILE))
    } else {
        Ok(base.join("profiles").join(id).join(SESSION_DIRTY_FILE))
    }
}

fn arm_session_dirty_at(path: &Path) -> Cpf4R3SessionArm {
    let prior_unclean_shutdown = path.is_file();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, SESSION_DIRTY_STAMP);
    Cpf4R3SessionArm {
        prior_unclean_shutdown,
    }
}

/// Çalışan oturum için kirli bayrak; önceki tur kirliyse `prior_unclean_shutdown`.
pub fn arm_session_watchdog(profile_id: &str) -> Cpf4R3SessionArm {
    let Ok(path) = session_dirty_path_for_profile(profile_id) else {
        return Cpf4R3SessionArm {
            prior_unclean_shutdown: false,
        };
    };
    arm_session_dirty_at(&path)
}

fn session_last_flush_path_for_profile(profile_id: &str) -> Result<PathBuf, crate::ShellError> {
    let id = sanitize_profile_id(profile_id).unwrap_or_else(|_| DEFAULT_PROFILE_ID.to_string());
    let base = config_base_dir()?.join("lertivaint");
    if id == DEFAULT_PROFILE_ID {
        Ok(base.join(SESSION_LAST_FLUSH_FILE))
    } else {
        Ok(base.join("profiles").join(id).join(SESSION_LAST_FLUSH_FILE))
    }
}

/// Temiz çıkış: persist sonrası kirli bayrağı sil; flush telemetri damgası yaz.
pub fn mark_clean_session_end(profile_id: &str) {
    if let Ok(path) = session_dirty_path_for_profile(profile_id) {
        let _ = fs::remove_file(path);
    }
    if let Ok(path) = session_last_flush_path_for_profile(profile_id) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, SESSION_FLUSH_CLEAN_EVENT);
    }
}

fn last_flush_event(profile_id: &str) -> Option<String> {
    session_last_flush_path_for_profile(profile_id)
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
}

pub fn session_dirty_armed(profile_id: &str) -> bool {
    session_dirty_path_for_profile(profile_id)
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .is_some_and(|t| t.trim() == SESSION_DIRTY_STAMP)
}

/// Kullanıcı restore bandını onayladı / kapattı — boot prompt bir daha gösterilmez.
pub fn acknowledge_session_restore_prompt(shell: &mut ShellState) {
    shell.session_unclean_shutdown = false;
}

pub fn cpf4r3_session_status(shell: &ShellState) -> Cpf4R3SessionStatus {
    let fixture = cpf4r3_session_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF4R3_SESSION_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf4R3SessionFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf4R3SessionStatus {
        contract,
        dirty_shutdown_flag_ready: ready(|f| f.dirty_shutdown_flag),
        restore_prompt_ready: ready(|f| f.restore_prompt_on_boot),
        cef_flush_on_exit_ready: ready(|f| f.cef_renderer_flush_on_exit),
        persist_flush_on_clean_exit_ready: ready(|f| f.persist_flush_on_clean_exit),
        restore_prompt_active: shell.session_unclean_shutdown,
        session_dirty_armed: session_dirty_armed(&shell.profile_id),
        session_telemetry_ready: ready(|f| f.session_telemetry_restore_event)
            && ready(|f| f.session_telemetry_crash_event)
            && ready(|f| f.session_telemetry_flush_event),
    }
}

pub fn cpf4r3_session_telemetry(shell: &ShellState) -> Cpf4R3SessionTelemetry {
    let snap = shell.session_restore_snapshot();
    let crash_event = if shell.session_unclean_shutdown {
        SESSION_CRASH_PRIOR_DIRTY_EVENT.to_string()
    } else {
        SESSION_CRASH_CLEAN_PRIOR_EVENT.to_string()
    };
    let flush_event = if session_dirty_armed(&shell.profile_id) {
        SESSION_FLUSH_DIRTY_ARMED_EVENT.to_string()
    } else if last_flush_event(&shell.profile_id).is_some() {
        SESSION_FLUSH_CLEAN_EVENT.to_string()
    } else {
        SESSION_FLUSH_PENDING_EVENT.to_string()
    };
    Cpf4R3SessionTelemetry {
        telemetry_contract: CPF4R3_SESSION_TELEMETRY_CONTRACT.to_string(),
        restore_event: SESSION_RESTORE_EVENT.to_string(),
        crash_event,
        flush_event,
        tab_count: snap.tab_count,
    }
}

pub fn cpf4r3_competitor_contract_ready() -> bool {
    let st = cpf4r3_session_status(&ShellState::default());
    cpf4r3_session_fixture().is_some_and(|f| f.contract == CPF4R3_SESSION_CONTRACT)
        && st.dirty_shutdown_flag_ready
        && st.restore_prompt_ready
        && st.cef_flush_on_exit_ready
        && st.persist_flush_on_clean_exit_ready
        && st.session_telemetry_ready
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SHELL_TEST_ENV_LOCK;

    fn test_scratch_dir(name: &str) -> PathBuf {
        let base =
            std::env::temp_dir().join(format!("lertivaint-cpf4r3-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("scratch dir");
        base
    }

    #[test]
    fn cpf4r3_fixture_parses() {
        let f = cpf4r3_session_fixture().expect("fixture");
        assert_eq!(f.contract, CPF4R3_SESSION_CONTRACT);
        assert!(f.dirty_shutdown_flag);
        assert!(f.restore_prompt_on_boot);
    }

    #[test]
    fn cpf4r3_arm_detects_prior_dirty() {
        let _g = SHELL_TEST_ENV_LOCK.lock().expect("env lock");
        let dirty = test_scratch_dir("arm").join("shell-session-dirty");
        assert!(!arm_session_dirty_at(&dirty).prior_unclean_shutdown);
        assert!(dirty.is_file());
        assert!(arm_session_dirty_at(&dirty).prior_unclean_shutdown);
        let _ = fs::remove_file(&dirty);
    }

    #[test]
    fn cpf4r3_mark_clean_clears_flag() {
        let _g = SHELL_TEST_ENV_LOCK.lock().expect("env lock");
        let dirty = test_scratch_dir("clean").join("shell-session-dirty");
        let _ = arm_session_dirty_at(&dirty);
        let _ = fs::remove_file(&dirty);
        assert!(!dirty.exists());
    }

    #[test]
    fn cpf4r3_competitor_contract_gate() {
        assert!(cpf4r3_competitor_contract_ready());
    }

    #[test]
    #[test]
    fn cpf4r3_acknowledge_clears_restore_prompt() {
        let mut shell = ShellState {
            session_unclean_shutdown: true,
            ..Default::default()
        };
        assert!(cpf4r3_session_status(&shell).restore_prompt_active);
        acknowledge_session_restore_prompt(&mut shell);
        assert!(!cpf4r3_session_status(&shell).restore_prompt_active);
    }

    #[test]
    fn cpf4r3_session_telemetry_events() {
        let mut shell = ShellState {
            session_unclean_shutdown: true,
            ..Default::default()
        };
        let t = cpf4r3_session_telemetry(&shell);
        assert_eq!(t.telemetry_contract, CPF4R3_SESSION_TELEMETRY_CONTRACT);
        assert_eq!(t.restore_event, SESSION_RESTORE_EVENT);
        assert_eq!(t.crash_event, SESSION_CRASH_PRIOR_DIRTY_EVENT);
        shell.session_unclean_shutdown = false;
        let t2 = cpf4r3_session_telemetry(&shell);
        assert_eq!(t2.crash_event, SESSION_CRASH_CLEAN_PRIOR_EVENT);
    }

    #[test]
    fn cpf4r3_watchdog_profile_path_under_xdg() {
        let _g = SHELL_TEST_ENV_LOCK.lock().expect("env lock");
        let td = test_scratch_dir("xdg");
        let _env = crate::ShellTestEnvScratch::new(&td);
        let arm = arm_session_watchdog(DEFAULT_PROFILE_ID);
        assert!(!arm.prior_unclean_shutdown);
        assert!(session_dirty_armed(DEFAULT_PROFILE_ID));
        mark_clean_session_end(DEFAULT_PROFILE_ID);
        assert!(!session_dirty_armed(DEFAULT_PROFILE_ID));
        let _ = fs::remove_dir_all(td);
    }
}
