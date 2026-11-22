//! Windows renderer sandbox — Job Object (SF-4); AppContainer ADR-469 sonraki daraltma.

use crate::sandbox::sandbox_enforcement_effective;
use std::sync::atomic::{AtomicBool, Ordering};

static WINDOWS_JOB_ATTACHED: AtomicBool = AtomicBool::new(false);

pub const WINDOWS_JOB_OBJECT_ENV: &str = "LERTIVAINT_WINDOWS_JOB_OBJECT";
pub const WINDOWS_APPCONTAINER_ENV: &str = "LERTIVAINT_WINDOWS_APPCONTAINER";

pub fn windows_job_object_attached() -> bool {
    WINDOWS_JOB_ATTACHED.load(Ordering::Relaxed)
        || std::env::var("LERTIVAINT_WINDOWS_JOB_ATTACHED")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
}

pub fn windows_job_object_requested() -> bool {
    if !sandbox_enforcement_effective() {
        return false;
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var(WINDOWS_JOB_OBJECT_ENV)
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or_else(|_| crate::sandbox::production_sandbox_preference_enabled())
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var(WINDOWS_JOB_OBJECT_ENV)
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    }
}

pub fn windows_job_object_effective() -> bool {
    windows_job_object_requested() && windows_job_object_attached()
}

pub fn windows_sandbox_production_requested() -> bool {
    windows_job_object_requested()
}

pub fn windows_appcontainer_requested() -> bool {
    std::env::var(WINDOWS_APPCONTAINER_ENV)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Renderer child: Job Object attach (Windows only).
pub fn try_apply_windows_renderer_job_object() -> Result<(), String> {
    if !windows_job_object_requested() {
        return Ok(());
    }
    if std::env::var("LERTIVAINT_WINDOWS_JOB_ATTACH")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
    {
        return Ok(());
    }
    #[cfg(target_os = "windows")]
    {
        apply_windows_job_object_impl()
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(())
    }
}

#[cfg(target_os = "windows")]
fn apply_windows_job_object_impl() -> Result<(), String> {
    use std::ptr::null_mut;
    use std::sync::Mutex;

    static JOB: Mutex<Option<isize>> = Mutex::new(None);

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateJobObjectW(
            lp_job_attributes: *mut std::ffi::c_void,
            lp_name: *const u16,
        ) -> isize;
        fn AssignProcessToJobObject(h_job: isize, h_process: isize) -> i32;
        fn GetCurrentProcess() -> isize;
        fn CloseHandle(h_object: isize) -> i32;
    }

    let job = unsafe { CreateJobObjectW(null_mut(), null_mut()) };
    if job == 0 || job == -1 {
        return Err(format!(
            "CreateJobObjectW failed (errno {})",
            std::io::Error::last_os_error()
        ));
    }
    let ok = unsafe { AssignProcessToJobObject(job, GetCurrentProcess()) };
    if ok == 0 {
        unsafe {
            CloseHandle(job);
        }
        return Err(format!(
            "AssignProcessToJobObject failed (errno {})",
            std::io::Error::last_os_error()
        ));
    }
    if let Ok(mut guard) = JOB.lock() {
        *guard = Some(job);
    }
    WINDOWS_JOB_ATTACHED.store(true, Ordering::Relaxed);
    std::env::set_var("LERTIVAINT_WINDOWS_JOB_ATTACHED", "1");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sf4_windows_job_requested_respects_env() {
        let _lock = crate::test_util::ENV_LOCK.lock().expect("env lock");
        std::env::remove_var(WINDOWS_JOB_OBJECT_ENV);
        std::env::remove_var("LERTIVAINT_SANDBOX_ENFORCE");
        assert!(!windows_job_object_requested());
        std::env::set_var("LERTIVAINT_SANDBOX_ENFORCE", "1");
        std::env::set_var(WINDOWS_JOB_OBJECT_ENV, "1");
        assert!(windows_job_object_requested());
        std::env::remove_var("LERTIVAINT_SANDBOX_ENFORCE");
        std::env::remove_var(WINDOWS_JOB_OBJECT_ENV);
    }
}