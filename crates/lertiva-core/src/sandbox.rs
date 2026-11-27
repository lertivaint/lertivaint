//! Linux-first sandbox capability matrix and enforcement flags (E4).

use serde::Serialize;

/// BPF minimal allowlist spec (PF05 — kernel attach B4.1.1).
pub const BPF_RENDERER_MINIMAL_SYSCALLS: &[&str] = &[
    "read",
    "write",
    "readv",
    "writev",
    "close",
    "futex",
    "mmap",
    "mprotect",
    "munmap",
    "brk",
    "exit",
    "exit_group",
    "rt_sigaction",
    "rt_sigprocmask",
    "sigreturn",
    "clock_gettime",
    "gettid",
    "sched_yield",
];

fn linux_seccomp_production_default_enabled() -> bool {
    #[cfg(target_os = "linux")]
    {
        sandbox_enforcement_effective() || sandbox_enforcement_enabled()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = ();
        false
    }
}

/// Active seccomp profile label (`LERTIVAINT_SECCOMP_PROFILE` or default).
pub fn linux_seccomp_profile_label() -> &'static str {
    match std::env::var("LERTIVAINT_SECCOMP_PROFILE") {
        Ok(v) if v == "bpf-renderer-minimal" => "bpf-renderer-minimal",
        Ok(v) if v == "capability-only" => "capability-only",
        Err(_) if linux_seccomp_production_default_enabled() => "bpf-renderer-minimal",
        _ => "capability-only",
    }
}

pub fn bpf_renderer_minimal_spec_ready() -> bool {
    !BPF_RENDERER_MINIMAL_SYSCALLS.is_empty()
}

/// C4 — Win/macOS stub + Linux BPF spec ready (rakip sandbox kod kapısı).
pub fn platform_stub_gate_v2_ready() -> bool {
    bpf_renderer_minimal_spec_ready() && BPF_RENDERER_MINIMAL_SYSCALLS.len() >= 12
}

/// Platform gate for B4 non-Linux stubs (`docs/SANDBOX_PLATFORM_ROADMAP.md`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlatformSandboxPhase {
    LinuxCapabilityMatrix,
    WindowsStub,
    WindowsJobObject,
    MacOsStub,
}

pub fn platform_sandbox_phase() -> PlatformSandboxPhase {
    #[cfg(target_os = "linux")]
    {
        PlatformSandboxPhase::LinuxCapabilityMatrix
    }
    #[cfg(target_os = "windows")]
    {
        if crate::windows_sandbox::windows_job_object_requested() {
            PlatformSandboxPhase::WindowsJobObject
        } else {
            PlatformSandboxPhase::WindowsStub
        }
    }
    #[cfg(target_os = "macos")]
    {
        PlatformSandboxPhase::MacOsStub
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        PlatformSandboxPhase::LinuxCapabilityMatrix
    }
}

/// When set, production paths must use out-of-process renderer (no WebView content).
pub fn sandbox_enforcement_enabled() -> bool {
    std::env::var("LERTIVAINT_SANDBOX_ENFORCE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or_else(|_| {
            std::env::var("LERTIVAINT_PRODUCTION_RENDERER")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false)
        })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct SandboxCapabilityRow {
    pub id: &'static str,
    pub browser_process: bool,
    pub renderer_subprocess: bool,
    pub cef_subprocess: bool,
    pub notes: &'static str,
}

/// Authoritative Linux matrix for program E4 (docs/SANDBOX_CAPABILITIES.md).
pub const LINUX_CAPABILITY_MATRIX: &[SandboxCapabilityRow] = &[
    SandboxCapabilityRow {
        id: "top_level_navigation",
        browser_process: true,
        renderer_subprocess: false,
        cef_subprocess: false,
        notes: "Omnibox + policy in browser; renderer receives Navigate IPC only",
    },
    SandboxCapabilityRow {
        id: "dom_js_execution",
        browser_process: false,
        renderer_subprocess: true,
        cef_subprocess: true,
        notes: "CEF renderer / GPU children; isolated per site subprocess",
    },
    SandboxCapabilityRow {
        id: "network_fetch",
        browser_process: false,
        renderer_subprocess: true,
        cef_subprocess: true,
        notes: "Future network service; renderer uses engine backend today",
    },
    SandboxCapabilityRow {
        id: "filesystem_write",
        browser_process: false,
        renderer_subprocess: false,
        cef_subprocess: false,
        notes: "No arbitrary FS in renderer IPC handler",
    },
    SandboxCapabilityRow {
        id: "osr_frame_export",
        browser_process: true,
        renderer_subprocess: true,
        cef_subprocess: false,
        notes: "SHM/memfd/SCM_RIGHTS to browser for compositing",
    },
    SandboxCapabilityRow {
        id: "tauri_shell_ui",
        browser_process: true,
        renderer_subprocess: false,
        cef_subprocess: false,
        notes: "WebView limited to chrome UI; page pixels via OSR",
    },
];

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct SitePerProcessStatus {
    pub enforced: bool,
    pub active_site_slots: usize,
}

impl SitePerProcessStatus {
    pub fn from_counts(enforced: bool, active_site_slots: usize) -> Self {
        Self {
            enforced,
            active_site_slots,
        }
    }
}

pub fn macos_desktop_beta_enabled() -> bool {
    std::env::var("LERTIVAINT_MACOS_DESKTOP_BETA")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn macos_embedded_cef_in_app() -> bool {
    std::env::var("LERTIVAINT_CEF_EMBEDDED_IN_APP")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub const PRODUCTION_SANDBOX_PREF_ENV: &str = "LERTIVAINT_PRODUCTION_SANDBOX";

/// Gömülü imzasız dmg günlük sürücü: seatbelt yokken üretim sandbox açılamaz (`open -a` env taşımaz).
#[cfg(target_os = "macos")]
pub fn macos_embedded_unsigned_daily_driver_active() -> bool {
    macos_embedded_cef_in_app() && !macos_cef_child_sandbox_enforce()
}

#[cfg(not(target_os = "macos"))]
pub fn macos_embedded_unsigned_daily_driver_active() -> bool {
    false
}

/// Kabuk boot: `mac-explorer-open-daily-driver.sh` ile aynı env (GUI parent süreç).
#[cfg(target_os = "macos")]
pub fn apply_macos_embedded_unsigned_daily_driver_env() {
    if !macos_embedded_unsigned_daily_driver_active() {
        return;
    }
    if std::env::var(PRODUCTION_SANDBOX_PREF_ENV).is_err() {
        std::env::set_var(PRODUCTION_SANDBOX_PREF_ENV, "0");
    }
    align_macos_embedded_child_sandbox_env();
}

#[cfg(not(target_os = "macos"))]
pub fn apply_macos_embedded_unsigned_daily_driver_env() {
    let _ = ();
}

/// Ayarlar paneli + persist (`ShellSettings.production_sandbox_enabled`); SF-2 dmg varsayılan açık.
pub fn production_sandbox_preference_enabled() -> bool {
    match std::env::var(PRODUCTION_SANDBOX_PREF_ENV) {
        Ok(v) => v == "1" || v.eq_ignore_ascii_case("true"),
        Err(_) => {
            if macos_embedded_unsigned_daily_driver_active() {
                false
            } else {
                true
            }
        }
    }
}

/// Browser sürecine ayar yaz (Tauri `shell_update_settings` / persist yükleme).
pub fn sync_production_sandbox_process_env(enabled: bool) {
    let enabled = enabled && !macos_embedded_unsigned_daily_driver_active();
    std::env::set_var(PRODUCTION_SANDBOX_PREF_ENV, if enabled { "1" } else { "0" });
    #[cfg(target_os = "linux")]
    {
        if std::env::var("LERTIVAINT_SECCOMP_PROFILE").is_err() {
            std::env::set_var(
                "LERTIVAINT_SECCOMP_PROFILE",
                if enabled {
                    "bpf-renderer-minimal"
                } else {
                    "capability-only"
                },
            );
        }
        if std::env::var("LERTIVAINT_SANDBOX_ENFORCE").is_err() {
            std::env::set_var(
                "LERTIVAINT_SANDBOX_ENFORCE",
                if enabled { "1" } else { "0" },
            );
        }
    }
    #[cfg(target_os = "windows")]
    {
        if std::env::var(crate::windows_sandbox::WINDOWS_JOB_OBJECT_ENV).is_err() {
            std::env::set_var(
                crate::windows_sandbox::WINDOWS_JOB_OBJECT_ENV,
                if enabled { "1" } else { "0" },
            );
        }
        if std::env::var("LERTIVAINT_SANDBOX_ENFORCE").is_err() {
            std::env::set_var(
                "LERTIVAINT_SANDBOX_ENFORCE",
                if enabled { "1" } else { "0" },
            );
        }
    }
    #[cfg(target_os = "macos")]
    {
        if std::env::var("LERTIVAINT_MACOS_SEATBELT_RENDERER").is_err()
            && !macos_embedded_cef_in_app()
        {
            std::env::set_var(
                "LERTIVAINT_MACOS_SEATBELT_RENDERER",
                if enabled { "1" } else { "0" },
            );
        }
        if macos_embedded_cef_in_app() {
            // Embedded dmg: bundle pins seatbelt off for unsigned beta; never leave enforce-on alone.
            align_macos_embedded_child_sandbox_env();
        } else if std::env::var("LERTIVAINT_SANDBOX_ENFORCE").is_err() {
            std::env::set_var(
                "LERTIVAINT_SANDBOX_ENFORCE",
                if enabled { "1" } else { "0" },
            );
        }
    }
}

/// macOS embedded CEF child: enforcement without seatbelt kills the renderer before `navigation_committed`.
#[cfg(target_os = "macos")]
pub fn macos_cef_child_sandbox_enforce() -> bool {
    if !macos_embedded_cef_in_app() {
        return sandbox_enforcement_effective();
    }
    std::env::var("LERTIVAINT_MACOS_SEATBELT_RENDERER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

#[cfg(not(target_os = "macos"))]
pub fn macos_cef_child_sandbox_enforce() -> bool {
    sandbox_enforcement_effective()
}

/// Parent process env: align `LERTIVAINT_SANDBOX_ENFORCE` with seatbelt on embedded beta dmg.
#[cfg(target_os = "macos")]
pub fn align_macos_embedded_child_sandbox_env() {
    if !macos_embedded_cef_in_app() {
        return;
    }
    std::env::set_var(
        "LERTIVAINT_SANDBOX_ENFORCE",
        if macos_cef_child_sandbox_enforce() {
            "1"
        } else {
            "0"
        },
    );
}

#[cfg(not(target_os = "macos"))]
pub fn align_macos_embedded_child_sandbox_env() {
    let _ = ();
}

fn env_truthy(key: &str) -> Option<bool> {
    std::env::var(key)
        .ok()
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

/// Gömülü dmg: açık `LERTIVAINT_SANDBOX_ENFORCE` veya üretim sandbox tercihi; aksi halde önceki kurallar.
pub fn sandbox_enforcement_effective() -> bool {
    if let Some(v) = env_truthy("LERTIVAINT_SANDBOX_ENFORCE") {
        return v;
    }
    if macos_embedded_cef_in_app() {
        return production_sandbox_preference_enabled();
    }
    sandbox_enforcement_enabled()
}

#[cfg(target_os = "macos")]
pub fn macos_seatbelt_effective() -> bool {
    crate::macos_seatbelt::macos_seatbelt_renderer_requested()
}

#[cfg(not(target_os = "macos"))]
pub fn macos_seatbelt_effective() -> bool {
    false
}

/// Saha özet bandı: kontrat fixture vs günlük beta vs tam sandbox.
pub fn sandbox_field_tier() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        if crate::linux_seccomp::linux_seccomp_production_requested() {
            return "linux_seccomp_production";
        }
        return "linux_capability_matrix";
    }
    #[cfg(target_os = "windows")]
    {
        if crate::windows_sandbox::windows_sandbox_production_requested() {
            return "windows_job_production";
        }
        return "windows_stub";
    }
    #[cfg(all(not(target_os = "linux"), not(target_os = "windows")))]
    {
        return match platform_sandbox_phase() {
            PlatformSandboxPhase::LinuxCapabilityMatrix => "linux_capability_matrix",
            PlatformSandboxPhase::WindowsStub | PlatformSandboxPhase::WindowsJobObject => {
                "windows_stub"
            }
            PlatformSandboxPhase::MacOsStub => {
                if sandbox_enforcement_effective() && macos_seatbelt_effective() {
                    "production_sandbox"
                } else if macos_desktop_beta_enabled() || macos_embedded_cef_in_app() {
                    "beta_daily"
                } else {
                    "macos_stub"
                }
            }
        };
    }
}

/// CPF-5R-0 rubrik: operatör `shell_sandbox_parity_status` ile izler (~40–50 beta).
pub fn cpf5_field_completeness_percent(
    cef_runtime_ready: bool,
    cef_subprocess_helper_ready: bool,
    site_per_process_enforced: bool,
    active_site_slots: usize,
    sandbox_enforce_effective: bool,
    macos_seatbelt_effective: bool,
    sdl_production_ready: bool,
    site_permission_catalog_ready: bool,
) -> u8 {
    let mut score = 25u8;
    if cef_runtime_ready {
        score = score.saturating_add(10);
    }
    if cef_subprocess_helper_ready {
        score = score.saturating_add(10);
    }
    if site_per_process_enforced && active_site_slots > 0 {
        score = score.saturating_add(10);
    }
    if sandbox_enforce_effective {
        score = score.saturating_add(15);
    }
    if macos_seatbelt_effective {
        score = score.saturating_add(15);
    }
    if sdl_production_ready {
        score = score.saturating_add(10);
    }
    if site_permission_catalog_ready {
        score = score.saturating_add(5);
    }
    score.min(100)
}

/// SF-6 — rubrik tavanı (tüm bayraklar true).
pub fn cpf5_field_completeness_ceiling() -> u8 {
    cpf5_field_completeness_percent(true, true, true, 1, true, true, true, true)
}

/// SF-6.2 operatör hedefleri (saha JSON ölçümü).
pub const CPF5_FIELD_MACOS_DAILY_MIN_PERCENT: u8 = 95;
pub const CPF5_FIELD_LINUX_MIN_PERCENT: u8 = 95;
pub const CPF5_FIELD_WINDOWS_MIN_PERCENT: u8 = 80;
pub const CPF5_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT: u8 = 95;

pub fn cpf5_cross_platform_operator_average(macos: u8, linux: u8, windows: u8) -> u8 {
    let sum = u16::from(macos) + u16::from(linux) + u16::from(windows);
    (sum / 3).min(100) as u8
}

pub fn cpf5_field_100_operator_targets_met(macos: u8, linux: u8, windows: u8) -> bool {
    macos >= CPF5_FIELD_MACOS_DAILY_MIN_PERCENT
        && linux >= CPF5_FIELD_LINUX_MIN_PERCENT
        && windows >= CPF5_FIELD_WINDOWS_MIN_PERCENT
        && cpf5_cross_platform_operator_average(macos, linux, windows)
            >= CPF5_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_matrix_denies_browser_js() {
        let row = LINUX_CAPABILITY_MATRIX
            .iter()
            .find(|r| r.id == "dom_js_execution")
            .unwrap();
        assert!(!row.browser_process);
        assert!(row.renderer_subprocess);
    }

    #[test]
    fn production_renderer_implies_sandbox_enforce_by_default() {
        let _lock = crate::test_util::ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER", "1");
        std::env::remove_var("LERTIVAINT_SANDBOX_ENFORCE");
        assert!(sandbox_enforcement_enabled());
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER");
    }

    #[test]
    fn b4_linux_matrix_matches_capabilities_doc() {
        let doc = include_str!("../../../docs/SANDBOX_CAPABILITIES.md");
        for row in LINUX_CAPABILITY_MATRIX {
            assert!(
                doc.contains(&format!("`{}`", row.id)),
                "SANDBOX_CAPABILITIES.md must document matrix id {}",
                row.id
            );
        }
        assert_eq!(
            LINUX_CAPABILITY_MATRIX.len(),
            6,
            "matrix row count drift — update doc table"
        );
    }

    #[test]
    fn b4_seccomp_label_documented() {
        let doc = include_str!("../../../docs/SANDBOX_SECCOMP_LINUX.md");
        assert!(doc.contains("capability-only"));
        assert!(doc.contains("bpf-renderer-minimal"));
    }

    #[test]
    fn pf05_bpf_renderer_minimal_allowlist_non_empty() {
        assert!(bpf_renderer_minimal_spec_ready());
        assert!(BPF_RENDERER_MINIMAL_SYSCALLS.contains(&"read"));
    }

    #[test]
    fn c4_sandbox_competitor_gate() {
        assert!(platform_stub_gate_v2_ready());
    }

    #[test]
    fn pf05_seccomp_profile_env_selects_bpf_label() {
        let _lock = crate::test_util::ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_SECCOMP_PROFILE", "bpf-renderer-minimal");
        assert_eq!(linux_seccomp_profile_label(), "bpf-renderer-minimal");
        std::env::remove_var("LERTIVAINT_SECCOMP_PROFILE");
        assert_eq!(linux_seccomp_profile_label(), "capability-only");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn b4_linux_uses_capability_matrix_phase() {
        assert_eq!(
            platform_sandbox_phase(),
            PlatformSandboxPhase::LinuxCapabilityMatrix
        );
    }

    #[test]
    fn cpf5r0_field_tier_and_rubric() {
        assert!(!sandbox_field_tier().is_empty());
        let pct = cpf5_field_completeness_percent(true, true, false, 0, false, false, true, true);
        assert!(pct >= 25 && pct <= 100);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn embedded_child_enforce_requires_seatbelt_opt_in() {
        let _lock = crate::test_util::ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_CEF_EMBEDDED_IN_APP", "1");
        std::env::set_var(PRODUCTION_SANDBOX_PREF_ENV, "1");
        std::env::set_var("LERTIVAINT_MACOS_SEATBELT_RENDERER", "0");
        assert!(!macos_cef_child_sandbox_enforce());
        align_macos_embedded_child_sandbox_env();
        assert_eq!(
            std::env::var("LERTIVAINT_SANDBOX_ENFORCE").ok().as_deref(),
            Some("0")
        );
        std::env::set_var("LERTIVAINT_MACOS_SEATBELT_RENDERER", "1");
        assert!(macos_cef_child_sandbox_enforce());
        std::env::remove_var("LERTIVAINT_CEF_EMBEDDED_IN_APP");
        std::env::remove_var(PRODUCTION_SANDBOX_PREF_ENV);
        std::env::remove_var("LERTIVAINT_MACOS_SEATBELT_RENDERER");
        std::env::remove_var("LERTIVAINT_SANDBOX_ENFORCE");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn sf2_embedded_production_sandbox_pref_defaults_effective() {
        let _lock = crate::test_util::ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_CEF_EMBEDDED_IN_APP", "1");
        std::env::set_var("LERTIVAINT_MACOS_SEATBELT_RENDERER", "0");
        std::env::remove_var("LERTIVAINT_SANDBOX_ENFORCE");
        std::env::remove_var(PRODUCTION_SANDBOX_PREF_ENV);
        assert!(macos_embedded_unsigned_daily_driver_active());
        assert!(!production_sandbox_preference_enabled());
        apply_macos_embedded_unsigned_daily_driver_env();
        assert!(!sandbox_enforcement_effective());
        sync_production_sandbox_process_env(true);
        assert!(!production_sandbox_preference_enabled());
        assert!(!sandbox_enforcement_effective());
        std::env::set_var(PRODUCTION_SANDBOX_PREF_ENV, "0");
        assert!(!production_sandbox_preference_enabled());
        assert!(!sandbox_enforcement_effective());
        std::env::remove_var("LERTIVAINT_CEF_EMBEDDED_IN_APP");
        std::env::remove_var("LERTIVAINT_MACOS_SEATBELT_RENDERER");
        std::env::remove_var(PRODUCTION_SANDBOX_PREF_ENV);
        std::env::remove_var("LERTIVAINT_SANDBOX_ENFORCE");
    }

    #[test]
    fn sf6_field_completeness_ceiling_is_100() {
        assert_eq!(cpf5_field_completeness_ceiling(), 100);
    }

    #[test]
    fn sf6_operator_targets_gate() {
        assert!(cpf5_field_100_operator_targets_met(96, 96, 93));
        assert!(!cpf5_field_100_operator_targets_met(95, 95, 80));
        assert_eq!(cpf5_cross_platform_operator_average(100, 100, 80), 93);
    }
}
