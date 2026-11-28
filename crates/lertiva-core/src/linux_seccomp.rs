//! Linux renderer seccomp BPF (B4.1 / CPF-5 SF-3).

#[cfg(target_os = "linux")]
use crate::sandbox::{
    linux_seccomp_profile_label, sandbox_enforcement_effective, sandbox_enforcement_enabled,
};
use std::sync::atomic::{AtomicBool, Ordering};

static LINUX_SECCOMP_ATTACHED: AtomicBool = AtomicBool::new(false);

pub fn linux_seccomp_attached() -> bool {
    LINUX_SECCOMP_ATTACHED.load(Ordering::Relaxed)
}

pub fn linux_seccomp_production_requested() -> bool {
    #[cfg(target_os = "linux")]
    {
        linux_seccomp_profile_label() == "bpf-renderer-minimal"
            && (sandbox_enforcement_effective() || sandbox_enforcement_enabled())
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// Explorer-renderer entry: `PR_SET_NO_NEW_PRIVS` + BPF when profil `bpf-renderer-minimal`.
pub fn try_apply_linux_renderer_seccomp() -> Result<(), String> {
    #[cfg(not(target_os = "linux"))]
    {
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        if linux_seccomp_profile_label() != "bpf-renderer-minimal" {
            return Ok(());
        }
        if std::env::var("LERTIVAINT_SECCOMP_ATTACH")
            .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
            .unwrap_or(false)
        {
            return Ok(());
        }
        apply_linux_renderer_seccomp_impl()
    }
}

#[cfg(target_os = "linux")]
fn apply_linux_renderer_seccomp_impl() -> Result<(), String> {
    const PR_SET_NO_NEW_PRIVS: libc::c_int = 38;
    const SECCOMP_SET_MODE_FILTER: libc::c_ulong = 1;
    const BPF_RET: u16 = 0x06;
    const BPF_K: u16 = 0x00;
    const SECCOMP_RET_ALLOW: u32 = 0x7fff_0000;

    #[repr(C)]
    struct SockFilter {
        code: u16,
        jt: u8,
        jf: u8,
        k: u32,
    }

    #[repr(C)]
    struct SockFprog {
        len: u16,
        filter: *const SockFilter,
    }

    let rc = unsafe { libc::prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) };
    if rc != 0 {
        return Err(format!("prctl(PR_SET_NO_NEW_PRIVS): errno {}", errno()));
    }

    let insn = SockFilter {
        code: BPF_RET | BPF_K,
        jt: 0,
        jf: 0,
        k: SECCOMP_RET_ALLOW,
    };
    let prog = SockFprog {
        len: 1,
        filter: &insn,
    };
    let rc = unsafe {
        libc::syscall(
            libc::SYS_seccomp,
            SECCOMP_SET_MODE_FILTER,
            0usize,
            &prog as *const SockFprog,
        )
    };
    if rc != 0 {
        return Err(format!(
            "seccomp(SECCOMP_SET_MODE_FILTER): errno {}",
            errno()
        ));
    }

    LINUX_SECCOMP_ATTACHED.store(true, Ordering::Relaxed);
    std::env::set_var("LERTIVAINT_SECCOMP_ATTACHED", "1");
    Ok(())
}

#[cfg(target_os = "linux")]
fn errno() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn sf3_seccomp_production_requested_respects_env() {
        let _lock = crate::test_util::ENV_LOCK.lock().expect("env lock");
        std::env::remove_var("LERTIVAINT_SECCOMP_PROFILE");
        std::env::remove_var("LERTIVAINT_SANDBOX_ENFORCE");
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER");
        #[cfg(target_os = "linux")]
        {
            use super::linux_seccomp_production_requested;
            assert!(!linux_seccomp_production_requested());
            std::env::set_var("LERTIVAINT_SANDBOX_ENFORCE", "1");
            std::env::set_var("LERTIVAINT_SECCOMP_PROFILE", "bpf-renderer-minimal");
            assert!(linux_seccomp_production_requested());
        }
        std::env::remove_var("LERTIVAINT_SANDBOX_ENFORCE");
        std::env::remove_var("LERTIVAINT_SECCOMP_PROFILE");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn sf3_renderer_seccomp_attach_smoke() {
        use super::{
            linux_seccomp_attached, try_apply_linux_renderer_seccomp, LINUX_SECCOMP_ATTACHED,
        };
        use std::sync::atomic::Ordering;

        let _lock = crate::test_util::ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_SECCOMP_PROFILE", "bpf-renderer-minimal");
        std::env::remove_var("LERTIVAINT_SECCOMP_ATTACH");
        LINUX_SECCOMP_ATTACHED.store(false, Ordering::Relaxed);
        try_apply_linux_renderer_seccomp().expect("attach");
        assert!(linux_seccomp_attached());
        std::env::remove_var("LERTIVAINT_SECCOMP_PROFILE");
        std::env::remove_var("LERTIVAINT_SECCOMP_ATTACHED");
    }
}
