//! Off-screen rendering metadata + mock BGRA preview (CEF OSR plug-in point).

use base64::{engine::general_purpose::STANDARD, Engine};
use std::hash::{Hash, Hasher};

pub const OSR_PREVIEW_WIDTH: u32 = 160;
pub const OSR_PREVIEW_HEIGHT: u32 = 120;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum OsrPipeline {
    /// Default mock renderer.
    Mock,
    /// CEF loaded; preview still gradient until real OnPaint.
    CefStub,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OsrFrameMeta {
    pub pixel_format: String,
    pub byte_len: u64,
    pub checksum_hex: String,
    pub preview_width: u32,
    pub preview_height: u32,
    pub preview_bgra_base64: String,
}

fn pixel_format_for(pipeline: OsrPipeline) -> String {
    match pipeline {
        OsrPipeline::Mock => "bgra8".into(),
        OsrPipeline::CefStub => "bgra8_cef_pipeline".into(),
    }
}

/// Stub frame: logical full size + downscaled BGRA preview for Tauri canvas.
pub fn mock_osr_for_url(url: &str, width: u32, height: u32, pipeline: OsrPipeline) -> OsrFrameMeta {
    let byte_len = u64::from(width) * u64::from(height) * 4;
    let preview = generate_bgra_preview(url, OSR_PREVIEW_WIDTH, OSR_PREVIEW_HEIGHT);
    let preview_bgra_base64 = STANDARD.encode(&preview);
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    preview.hash(&mut hasher);
    url.hash(&mut hasher);
    pipeline.hash(&mut hasher);
    OsrFrameMeta {
        pixel_format: if preview_bgra_base64.is_empty() {
            "none".into()
        } else {
            pixel_format_for(pipeline)
        },
        byte_len,
        checksum_hex: format!("{:016x}", hasher.finish()),
        preview_width: OSR_PREVIEW_WIDTH,
        preview_height: OSR_PREVIEW_HEIGHT,
        preview_bgra_base64,
    }
}

fn generate_bgra_preview(url: &str, width: u32, height: u32) -> Vec<u8> {
    let mut seed = 0u32;
    for b in url.as_bytes() {
        seed = seed.wrapping_mul(31).wrapping_add(u32::from(*b));
    }
    let mut out = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let t = (x.wrapping_add(y).wrapping_add(seed)) % 256;
            out.push((t as u8).wrapping_add(40)); // B
            out.push((t as u8).wrapping_add(90)); // G
            out.push((t as u8).wrapping_add(120)); // R
            out.push(255); // A
        }
    }
    out
}
