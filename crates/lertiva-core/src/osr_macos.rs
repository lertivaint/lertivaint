//! Dβ3 — macOS OSR profili R3 (Tauri external texture / Metal yolu).

use serde::Serialize;

fn env_on(name: &str) -> bool {
    std::env::var(name).map(|v| v == "1" || v.eq_ignore_ascii_case("true")) == Ok(true)
}

pub const MACOS_R3_DOC: &str = "docs/OSR_HARDWARE_MATRIX.md — R3 Win/macOS Tauri external texture";

pub fn macos_metal_external_texture_enabled() -> bool {
    env_on("LERTIVAINT_MACOS_METAL_EXTERNAL_TEXTURE")
}

/// Whether this build targets macOS (compile-time).
pub fn macos_r3_applicable() -> bool {
    cfg!(target_os = "macos")
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct MacosOsrR3Gate {
    pub applicable: bool,
    pub metal_external_texture: bool,
    pub tauri_wgpu_external: bool,
    pub cpu_fallback: bool,
    pub r3_production_ready: bool,
}

/// UD3.3 — staged CEF + macOS beta için Metal R3 ürün env.
pub fn apply_macos_metal_product_env_if_unset() {
    #[cfg(target_os = "macos")]
    {
        let product = std::env::var("LERTIVAINT_MACOS_METAL_PRODUCT")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let beta = std::env::var("LERTIVAINT_MACOS_DESKTOP_BETA")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let embedded = std::env::var("LERTIVAINT_CEF_EMBEDDED_IN_APP")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        // Gömülü Intel vitrin: önce CPU BGRA OSR (Metal R3 child'ta sorun çıkarabiliyor).
        if embedded && std::env::consts::ARCH == "x86_64" {
            return;
        }
        if !product && !beta {
            return;
        }
        for (key, value) in [
            ("LERTIVAINT_MACOS_METAL_EXTERNAL_TEXTURE", "1"),
            ("LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE", "1"),
            ("LERTIVAINT_OSR_GPU", "1"),
            ("LERTIVAINT_OSR_SHM", "1"),
        ] {
            if std::env::var(key).is_err() {
                std::env::set_var(key, value);
            }
        }
        if std::env::consts::ARCH == "aarch64" {
            for (key, value) in [
                ("LERTIVAINT_TAURI_WGPU_SURFACE_LIVE", "1"),
                ("LERTIVAINT_TAURI_WGPU_WINDOW_PRESENT", "1"),
                ("LERTIVAINT_TAURI_WGPU_HW_PRESENT", "1"),
                ("LERTIVAINT_OSR_DMABUF", "1"),
                ("LERTIVAINT_OSR_GPU_MEMFD", "1"),
            ] {
                if std::env::var(key).is_err() {
                    std::env::set_var(key, value);
                }
            }
        }
    }
}

pub fn evaluate_macos_osr_r3_gate() -> MacosOsrR3Gate {
    let applicable = macos_r3_applicable();
    let metal_external_texture = macos_metal_external_texture_enabled();
    let tauri_wgpu_external = env_on("LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE");
    let cpu_fallback = crate::osr_production::cpu_fallback_available();
    let r3_production_ready =
        applicable && metal_external_texture && tauri_wgpu_external && cpu_fallback;
    MacosOsrR3Gate {
        applicable,
        metal_external_texture,
        tauri_wgpu_external,
        cpu_fallback,
        r3_production_ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::ENV_LOCK;

    const MACOS_R3_ENV_KEYS: &[&str] = &[
        "LERTIVAINT_MACOS_METAL_EXTERNAL_TEXTURE",
        "LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE",
        "LERTIVAINT_OSR_SHM",
        "LERTIVAINT_OSR_GPU",
        "LERTIVAINT_OSR_FD",
    ];

    #[test]
    fn b5_macos_r3_matrix_documents_profile() {
        let doc = include_str!("../../../docs/OSR_HARDWARE_MATRIX.md");
        assert!(doc.contains("R3"));
        assert!(doc.contains("LERTIVAINT_MACOS_METAL_EXTERNAL_TEXTURE"));
    }

    #[test]
    fn macos_r3_deferred_off_darwin_when_env_unset() {
        if !macos_r3_applicable() {
            let gate = evaluate_macos_osr_r3_gate();
            assert!(!gate.applicable);
            assert!(!gate.r3_production_ready);
            return;
        }
        let _g = ENV_LOCK.lock().expect("env lock");
        for key in MACOS_R3_ENV_KEYS {
            std::env::remove_var(key);
        }
        let gate = evaluate_macos_osr_r3_gate();
        assert!(!gate.r3_production_ready);
    }

    #[test]
    fn macos_r3_ready_on_darwin_when_profile_env_set() {
        if !macos_r3_applicable() {
            return;
        }
        let _g = ENV_LOCK.lock().expect("env lock");
        for key in MACOS_R3_ENV_KEYS {
            std::env::set_var(key, "1");
        }
        let gate = evaluate_macos_osr_r3_gate();
        assert!(gate.r3_production_ready);
        for key in MACOS_R3_ENV_KEYS {
            std::env::remove_var(key);
        }
    }
}
