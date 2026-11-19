//! UD3.3 — macOS Metal external texture (ürün yolu, gate sonrası upload).

use lertiva_core::osr_macos::{evaluate_macos_osr_r3_gate, MacosOsrR3Gate};
use serde::Serialize;

use crate::GpuTextureStage;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct MacosMetalProductStage {
    pub gate: MacosOsrR3Gate,
    pub texture_stage: Option<GpuTextureStage>,
    pub product_path: String,
}

/// Metal R3 hazırsa BGRA → wgpu + Tauri external texture etiketi.
/// Kabuk HUD: wgpu stage alanlarına göre paint yolu.
pub fn osr_paint_path_from_texture_stage(texture: &GpuTextureStage) -> &'static str {
    if texture.tauri_hw_present.is_some() {
        return "tauri-hw-present";
    }
    if texture.tauri_window_present.is_some() {
        return "tauri-window-present";
    }
    if texture.tauri_live_surface.is_some() {
        return "tauri-live-surface";
    }
    if texture.tauri_external_texture.is_some() {
        return "tauri-external";
    }
    if texture.status.contains("wgpu_texture") || texture.backend == "metal" {
        return "metal-texture";
    }
    "cpu-canvas"
}

/// Kabuk IPC: paint yolu → ürün yolu etiketi (snake_case).
pub fn osr_product_path_from_paint_path(paint_path: &str) -> String {
    match paint_path {
        "tauri-hw-present" => "tauri_hw_present".into(),
        "tauri-window-present" => "tauri_window_present".into(),
        "tauri-live-surface" => "tauri_live_surface".into(),
        "tauri-external" => "tauri_external_texture".into(),
        "metal-texture" => "metal_external_texture".into(),
        "cpu-canvas" => "cpu_preview".into(),
        other => other.replace('-', "_"),
    }
}

/// Kabuk HUD: SHM → Metal/wgpu stage sonrası paint yolu etiketi.
pub fn osr_paint_path_from_metal_stage(stage: &MacosMetalProductStage) -> &'static str {
    if let Some(tex) = stage.texture_stage.as_ref() {
        return osr_paint_path_from_texture_stage(tex);
    }
    if stage.product_path == "metal_external_texture" {
        return "metal-texture";
    }
    "cpu-canvas"
}

pub fn stage_macos_metal_product_from_bgra(
    width: u32,
    height: u32,
    bgra: &[u8],
) -> Result<MacosMetalProductStage, String> {
    let gate = evaluate_macos_osr_r3_gate();
    if !gate.applicable {
        return Ok(MacosMetalProductStage {
            gate,
            texture_stage: None,
            product_path: "not_macos".into(),
        });
    }
    if !gate.r3_production_ready {
        return Ok(MacosMetalProductStage {
            gate,
            texture_stage: None,
            product_path: "cpu_preview".into(),
        });
    }
    if !crate::enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 for macOS metal product path".into());
    }
    let texture_stage = crate::upload_bgra(width, height, bgra)?;
    Ok(MacosMetalProductStage {
        gate,
        texture_stage: Some(texture_stage),
        product_path: "metal_external_texture".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ud33_non_macos_reports_not_applicable_path() {
        let out = stage_macos_metal_product_from_bgra(2, 2, &[0u8; 16]).unwrap();
        if cfg!(not(target_os = "macos")) {
            assert_eq!(out.product_path, "not_macos");
        }
    }

    #[test]
    fn paint_path_metal_without_tauri() {
        let stage = MacosMetalProductStage {
            gate: evaluate_macos_osr_r3_gate(),
            texture_stage: None,
            product_path: "metal_external_texture".into(),
        };
        assert_eq!(osr_paint_path_from_metal_stage(&stage), "metal-texture");
    }

    #[test]
    fn product_path_from_hw_present_paint() {
        assert_eq!(
            osr_product_path_from_paint_path("tauri-hw-present"),
            "tauri_hw_present"
        );
    }
}
