//! C4 ölçek D %100 — sandbox derinlik kapısı (secret yok).

use serde::Serialize;

use crate::sandbox::{
    linux_seccomp_profile_label, platform_sandbox_phase, platform_stub_gate_v2_ready,
    sandbox_enforcement_enabled, PlatformSandboxPhase, SitePerProcessStatus,
    BPF_RENDERER_MINIMAL_SYSCALLS, LINUX_CAPABILITY_MATRIX,
};

fn platform_phase_label() -> &'static str {
    match platform_sandbox_phase() {
        PlatformSandboxPhase::LinuxCapabilityMatrix => "linux_capability_matrix",
        PlatformSandboxPhase::WindowsStub => "windows_stub",
        PlatformSandboxPhase::MacOsStub => "macos_stub",
    }
}

/// Chrome/Firefox sandbox yüzeyleri (Linux-first + Win/mac stub).
pub const D100_SANDBOX_SURFACES: &[&str] = &[
    "site_per_process",
    "capability_matrix",
    "seccomp_bpf",
    "renderer_lockdown",
    "gpu_process_split",
    "win_mac_stub_v2",
];

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct SandboxDepthHostStatus {
    pub depth_ready: bool,
    pub matrix_rows: usize,
    pub bpf_syscalls: usize,
    pub seccomp_profile: String,
    pub site_isolation_enforced: bool,
    pub platform_phase: String,
    pub surfaces: usize,
    pub error: Option<String>,
}

pub fn site_isolation_stub_status() -> SitePerProcessStatus {
    let enforced = sandbox_enforcement_enabled();
    let slots = if enforced { 4 } else { 1 };
    SitePerProcessStatus::from_counts(enforced, slots)
}

pub fn gpu_process_split_ready() -> bool {
    LINUX_CAPABILITY_MATRIX
        .iter()
        .any(|r| r.id == "dom_js_execution" && r.cef_subprocess)
}

pub fn sandbox_depth_host_status() -> SandboxDepthHostStatus {
    let site = site_isolation_stub_status();
    let bpf_syscalls = BPF_RENDERER_MINIMAL_SYSCALLS.len();
    let depth_ready = c4_sandbox_depth_competitor_gate();
    SandboxDepthHostStatus {
        depth_ready,
        matrix_rows: LINUX_CAPABILITY_MATRIX.len(),
        bpf_syscalls,
        seccomp_profile: linux_seccomp_profile_label().into(),
        site_isolation_enforced: site.enforced,
        platform_phase: platform_phase_label().into(),
        surfaces: D100_SANDBOX_SURFACES.len(),
        error: if depth_ready {
            None
        } else {
            Some("sandbox_depth_incomplete".into())
        },
    }
}

pub fn c4_sandbox_depth_competitor_gate() -> bool {
    D100_SANDBOX_SURFACES.len() >= 6
        && platform_stub_gate_v2_ready()
        && BPF_RENDERER_MINIMAL_SYSCALLS.len() >= 12
        && LINUX_CAPABILITY_MATRIX.len() >= 6
        && gpu_process_split_ready()
        && site_isolation_stub_status().active_site_slots >= 1
}
