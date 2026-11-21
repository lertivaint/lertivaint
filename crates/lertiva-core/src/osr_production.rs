//! E5 — OSR üretim yolu gate (SCM validate, e2e_wired, CPU fallback).

use crate::osr_dmabuf;
use crate::osr_e2e_metrics;
use crate::osr_shm;
use serde::Serialize;

fn env_on(name: &str) -> bool {
    std::env::var(name).map(|v| v == "1" || v.eq_ignore_ascii_case("true")) == Ok(true)
}

/// Production readiness for the OSR → GPU → Tauri chain (`osr-e2e` profile).
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct OsrProductionGate {
    pub scm_dmabuf_validate: bool,
    pub cef_scm_wgpu_e2e: bool,
    pub e2e_metrics: bool,
    pub vk_or_wgpu_bind: bool,
    pub cpu_fallback_available: bool,
    pub production_ready: bool,
}

pub const CPU_FALLBACK_DOC: &str =
    "read_osr_shm + canvas BGRA blit when GPU/memfd path unavailable (docs/OSR_PRODUCTION.md)";

pub fn cpu_fallback_available() -> bool {
    osr_shm::enabled() || env_on("LERTIVAINT_OSR_FD")
}

pub fn vk_or_wgpu_bind_configured() -> bool {
    env_on("LERTIVAINT_WGPU_CREATE_EXTERNAL_TEXTURE")
        || env_on("LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE")
        || env_on("LERTIVAINT_VULKAN_PRESENT_QUEUE")
}

pub fn evaluate_osr_production_gate() -> OsrProductionGate {
    let scm_dmabuf_validate = osr_dmabuf::cef_scm_dmabuf_validate_active();
    let cef_scm_wgpu_e2e = osr_dmabuf::cef_scm_wgpu_e2e_enabled();
    let e2e_metrics = osr_e2e_metrics::osr_e2e_metrics_enabled();
    let vk_or_wgpu_bind = vk_or_wgpu_bind_configured();
    let cpu_fallback_available = cpu_fallback_available();
    let production_ready =
        scm_dmabuf_validate && cef_scm_wgpu_e2e && e2e_metrics && vk_or_wgpu_bind;
    OsrProductionGate {
        scm_dmabuf_validate,
        cef_scm_wgpu_e2e,
        e2e_metrics,
        vk_or_wgpu_bind,
        cpu_fallback_available,
        production_ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn production_gate_ready_under_osr_e2e_env() {
        let _g = ENV_LOCK.lock().expect("env lock");
        for key in [
            "LERTIVAINT_CEF_SCM_DMABUF_VALIDATE",
            "LERTIVAINT_CEF_FD_PRIME_SCM",
            "LERTIVAINT_CEF_REAL_DMABUF_FD",
            "LERTIVAINT_CEF_SCM_WGPU_E2E",
            "LERTIVAINT_OSR_E2E_METRICS",
            "LERTIVAINT_WGPU_CREATE_EXTERNAL_TEXTURE",
            "LERTIVAINT_OSR_SHM",
        ] {
            std::env::set_var(key, "1");
        }
        let gate = evaluate_osr_production_gate();
        assert!(gate.production_ready);
        assert!(gate.cpu_fallback_available);
        for key in [
            "LERTIVAINT_CEF_SCM_DMABUF_VALIDATE",
            "LERTIVAINT_CEF_FD_PRIME_SCM",
            "LERTIVAINT_CEF_REAL_DMABUF_FD",
            "LERTIVAINT_CEF_SCM_WGPU_E2E",
            "LERTIVAINT_OSR_E2E_METRICS",
            "LERTIVAINT_WGPU_CREATE_EXTERNAL_TEXTURE",
            "LERTIVAINT_OSR_SHM",
        ] {
            std::env::remove_var(key);
        }
    }

    #[test]
    fn cpu_fallback_doc_non_empty() {
        assert!(!CPU_FALLBACK_DOC.is_empty());
    }

    #[test]
    fn b5_hardware_matrix_documents_profiles() {
        let doc = include_str!("../../../docs/OSR_HARDWARE_MATRIX.md");
        for needle in [
            "R1",
            "R2",
            "R3",
            "e2e_wired",
            "LERTIVAINT_OSR_E2E_REQUIRE_GPU",
        ] {
            assert!(doc.contains(needle), "OSR_HARDWARE_MATRIX missing {needle}");
        }
    }

    #[test]
    fn b5_osr_frame_budget_constant() {
        use crate::perf_budget::OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS;
        assert_eq!(OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS, 33);
        let perf = include_str!("../../../docs/PERFORMANCE_BUDGET.md");
        assert!(perf.contains("OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS"));
    }

    #[test]
    fn osr_fluidity_intel_tier_hz_constants() {
        use crate::perf_budget::{
            OSR_FLUIDITY_INTEL_FELT_ASPIRATIONAL_HZ, OSR_FLUIDITY_INTEL_FELT_MID_HZ,
            OSR_FLUIDITY_INTEL_MIN_HZ,
        };
        assert_eq!(OSR_FLUIDITY_INTEL_MIN_HZ, 12.0);
        assert_eq!(OSR_FLUIDITY_INTEL_FELT_MID_HZ, 30.0);
        assert_eq!(OSR_FLUIDITY_INTEL_FELT_ASPIRATIONAL_HZ, 45.0);
    }
}
