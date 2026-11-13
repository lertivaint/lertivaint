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
}
