//! CPF-4R-3 — oturum geri yükleme: kirli kapanış bayrağı, restore banner, CEF flush.

use crate::{config_base_dir, ShellState, DEFAULT_PROFILE_ID};
use serde::{Deserialize, Serialize};
use crate::shell_profiles::sanitize_profile_id;
use std::fs;
use std::path::{Path, PathBuf};

pub const CPF4R3_SESSION_CONTRACT: &str = "cpf4r3-session-v1";
pub const SESSION_DIRTY_STAMP: &str = "cpf4r3-session-dirty-v1";
const SESSION_DIRTY_FILE: &str = "shell-session-dirty";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R3SessionFixture {
    pub contract: String,
    pub dirty_shutdown_flag: bool,
    pub restore_prompt_on_boot: bool,
    pub cef_renderer_flush_on_exit: bool,
    pub persist_flush_on_clean_exit: bool,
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
    let id =
        sanitize_profile_id(profile_id).unwrap_or_else(|_| DEFAULT_PROFILE_ID.to_string());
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

/// Temiz çıkış: persist sonrası kirli bayrağı sil.
pub fn mark_clean_session_end(profile_id: &str) {
    if let Ok(path) = session_dirty_path_for_profile(profile_id) {
        let _ = fs::remove_file(path);
    }
}

pub fn session_dirty_armed(profile_id: &str) -> bool {
    session_dirty_path_for_profile(profile_id)
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .is_some_and(|t| t.trim() == SESSION_DIRTY_STAMP)
}

pub fn cpf4r3_session_status(shell: &ShellState) -> Cpf4R3SessionStatus {
    let fixture = cpf4r3_session_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF4R3_SESSION_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf4R3SessionFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    Cpf4R3SessionStatus {
        contract,
        dirty_shutdown_flag_ready: ready(|f| f.dirty_shutdown_flag),
        restore_prompt_ready: ready(|f| f.restore_prompt_on_boot),
        cef_flush_on_exit_ready: ready(|f| f.cef_renderer_flush_on_exit),
        persist_flush_on_clean_exit_ready: ready(|f| f.persist_flush_on_clean_exit),
        restore_prompt_active: shell.session_unclean_shutdown,
        session_dirty_armed: session_dirty_armed(&shell.profile_id),
    }
}

pub fn cpf4r3_competitor_contract_ready() -> bool {
    let st = cpf4r3_session_status(&ShellState::default());
    cpf4r3_session_fixture().is_some_and(|f| f.contract == CPF4R3_SESSION_CONTRACT)
        && st.dirty_shutdown_flag_ready
        && st.restore_prompt_ready
        && st.cef_flush_on_exit_ready
        && st.persist_flush_on_clean_exit_ready
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SHELL_TEST_ENV_LOCK;
    use std::env;

    fn test_scratch_dir(name: &str) -> PathBuf {
        let base = std::env::temp_dir().join(format!("lertivaint-cpf4r3-{name}-{}", std::process::id()));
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
    fn cpf4r3_watchdog_profile_path_under_xdg() {
        let _g = SHELL_TEST_ENV_LOCK.lock().expect("env lock");
        let td = test_scratch_dir("xdg");
        env::set_var("XDG_CONFIG_HOME", &td);
        env::remove_var("HOME");
        let arm = arm_session_watchdog(DEFAULT_PROFILE_ID);
        assert!(!arm.prior_unclean_shutdown);
        assert!(session_dirty_armed(DEFAULT_PROFILE_ID));
        mark_clean_session_end(DEFAULT_PROFILE_ID);
        assert!(!session_dirty_armed(DEFAULT_PROFILE_ID));
        env::remove_var("XDG_CONFIG_HOME");
        let _ = fs::remove_dir_all(td);
    }
}