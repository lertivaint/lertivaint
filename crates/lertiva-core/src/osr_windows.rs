//! PF04 — Windows OSR profili R3w (Tauri external texture yolu).

use serde::Serialize;

fn env_on(name: &str) -> bool {
    std::env::var(name).map(|v| v == "1" || v.eq_ignore_ascii_case("true")) == Ok(true)
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct WindowsOsrR3Gate {
    pub applicable: bool,
    pub d3d12_external_texture: bool,
    pub tauri_wgpu_external: bool,
    pub cpu_fallback: bool,
    pub r3w_production_ready: bool,
}

pub fn windows_r3w_applicable() -> bool {
    cfg!(target_os = "windows")
}

pub fn windows_d3d12_external_texture_enabled() -> bool {
    env_on("LERTIVAINT_WINDOWS_D3D12_EXTERNAL_TEXTURE")
}

pub fn evaluate_windows_osr_r3w_gate() -> WindowsOsrR3Gate {
    let applicable = windows_r3w_applicable();
    let d3d12_external_texture = windows_d3d12_external_texture_enabled();
    let tauri_wgpu_external = env_on("LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE");
    let cpu_fallback = crate::osr_production::cpu_fallback_available();
    let r3w_production_ready =
        applicable && d3d12_external_texture && tauri_wgpu_external && cpu_fallback;
    WindowsOsrR3Gate {
        applicable,
        d3d12_external_texture,
        tauri_wgpu_external,
        cpu_fallback,
        r3w_production_ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::ENV_LOCK;

    #[test]
    fn pf04_r3w_matrix_documents_profile() {
        let doc = include_str!("../../../docs/OSR_HARDWARE_MATRIX.md");
        assert!(doc.contains("R3w"));
        assert!(doc.contains("LERTIVAINT_WINDOWS_D3D12_EXTERNAL_TEXTURE"));
    }

    #[test]
    fn windows_r3w_deferred_when_env_unset() {
        let gate = evaluate_windows_osr_r3w_gate();
        if windows_r3w_applicable() {
            assert!(!gate.r3w_production_ready);
        } else {
            assert!(!gate.applicable);
        }
    }

    #[test]
    fn windows_r3w_ready_on_windows_when_profile_env_set() {
        if !windows_r3w_applicable() {
            return;
        }
        let _g = ENV_LOCK.lock().expect("env lock");
        for key in [
            "LERTIVAINT_WINDOWS_D3D12_EXTERNAL_TEXTURE",
            "LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE",
            "LERTIVAINT_OSR_SHM",
        ] {
            std::env::set_var(key, "1");
        }
        let gate = evaluate_windows_osr_r3w_gate();
        assert!(gate.r3w_production_ready);
        for key in [
            "LERTIVAINT_WINDOWS_D3D12_EXTERNAL_TEXTURE",
            "LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE",
            "LERTIVAINT_OSR_SHM",
        ] {
            std::env::remove_var(key);
        }
    }
}
