//! Off-screen rendering metadata + mock BGRA preview (CEF OSR plug-in point).

use base64::{engine::general_purpose::STANDARD, Engine};
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};

/// UD1.4 — her boya / tick'te önizleme değişir (canlı döngü hissi).
static PAINT_TICK: AtomicU64 = AtomicU64::new(0);

pub fn bump_paint_tick() -> u64 {
    PAINT_TICK.fetch_add(1, Ordering::Relaxed)
}

pub const OSR_PREVIEW_WIDTH: u32 = 160;
pub const OSR_PREVIEW_HEIGHT: u32 = 120;
pub const OSR_PREVIEW_MAX_DIM: u32 = 512;

/// IPC preview texture size (downscale target). Override for dev; capped for base64 budget.
pub fn preview_dimensions() -> (u32, u32) {
    (
        parse_preview_env("LERTIVAINT_OSR_PREVIEW_WIDTH", OSR_PREVIEW_WIDTH),
        parse_preview_env("LERTIVAINT_OSR_PREVIEW_HEIGHT", OSR_PREVIEW_HEIGHT),
    )
}

fn parse_preview_env(key: &str, default: u32) -> u32 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(default)
        .clamp(1, OSR_PREVIEW_MAX_DIM)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum OsrPipeline {
    /// Default mock renderer.
    Mock,
    /// CEF loaded; preview still gradient until real OnPaint.
    CefStub,
    /// CEF embed OSR — buffer from real `OnPaint`.
    #[cfg_attr(not(feature = "cef-embed"), allow(dead_code))]
    CefOnpaint,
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
        OsrPipeline::CefOnpaint => "bgra8_cef_onpaint".into(),
    }
}

/// Build IPC metadata from a downscaled BGRA buffer (CEF `OnPaint` target).
pub fn frame_meta_from_bgra_preview(
    url: &str,
    logical_width: u32,
    logical_height: u32,
    preview_bgra: &[u8],
    preview_width: u32,
    preview_height: u32,
    pipeline: OsrPipeline,
) -> OsrFrameMeta {
    let byte_len = u64::from(logical_width) * u64::from(logical_height) * 4;
    let preview_bgra_base64 = STANDARD.encode(preview_bgra);
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    preview_bgra.hash(&mut hasher);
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
        preview_width,
        preview_height,
        preview_bgra_base64,
    }
}

/// Nearest-neighbor downscale for OSR preview (spike; CEF OnPaint will call this).
#[cfg_attr(not(feature = "cef-ffi"), allow(dead_code))]
pub fn downscale_bgra_nearest(
    src: &[u8],
    src_w: u32,
    src_h: u32,
    dst_w: u32,
    dst_h: u32,
) -> Option<Vec<u8>> {
    let expected = usize::try_from(src_w)
        .ok()?
        .saturating_mul(usize::try_from(src_h).ok()?)
        .saturating_mul(4);
    if src.len() != expected {
        return None;
    }
    let mut out = Vec::with_capacity((dst_w * dst_h * 4) as usize);
    for y in 0..dst_h {
        let sy = y * src_h / dst_h;
        for x in 0..dst_w {
            let sx = x * src_w / dst_w;
            let i = (sy * src_w + sx) as usize * 4;
            out.extend_from_slice(&src[i..i + 4]);
        }
    }
    Some(out)
}

pub(crate) fn generate_bgra_preview(url: &str, width: u32, height: u32) -> Vec<u8> {
    let mut seed = bump_paint_tick() as u32;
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

/// UD1.3 — hata yolu: boş önizleme (synthetic gradient yok).
pub fn error_osr_placeholder(width: u32, height: u32) -> OsrFrameMeta {
    let _ = (width, height);
    let (pw, ph) = preview_dimensions();
    OsrFrameMeta {
        pixel_format: "bgra8_error".into(),
        byte_len: 0,
        checksum_hex: "error".into(),
        preview_width: pw,
        preview_height: ph,
        preview_bgra_base64: String::new(),
    }
}

/// Stub frame: logical full size + downscaled BGRA preview for Tauri canvas.
pub fn mock_osr_for_url(url: &str, width: u32, height: u32, pipeline: OsrPipeline) -> OsrFrameMeta {
    let (pw, ph) = preview_dimensions();
    let preview = generate_bgra_preview(url, pw, ph);
    frame_meta_from_bgra_preview(url, width, height, &preview, pw, ph, pipeline)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downscale_nearest_halves() {
        let src = vec![
            255u8, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 128, 128, 128, 255,
        ];
        let out = downscale_bgra_nearest(&src, 2, 2, 1, 1).expect("downscale");
        assert_eq!(out.len(), 4);
        assert_eq!(out, [255, 0, 0, 255]);
    }

    #[test]
    fn frame_meta_sets_cef_pixel_format() {
        let preview = vec![0u8; (OSR_PREVIEW_WIDTH * OSR_PREVIEW_HEIGHT * 4) as usize];
        let meta = frame_meta_from_bgra_preview(
            "https://example.com",
            800,
            600,
            &preview,
            OSR_PREVIEW_WIDTH,
            OSR_PREVIEW_HEIGHT,
            OsrPipeline::CefStub,
        );
        assert_eq!(meta.pixel_format, "bgra8_cef_pipeline");
        assert_eq!(meta.byte_len, 800 * 600 * 4);
    }

    #[test]
    fn preview_dimensions_respects_cap() {
        std::env::set_var("LERTIVAINT_OSR_PREVIEW_WIDTH", "9999");
        let (w, _) = preview_dimensions();
        assert_eq!(w, OSR_PREVIEW_MAX_DIM);
        std::env::remove_var("LERTIVAINT_OSR_PREVIEW_WIDTH");
    }

    #[test]
    fn onpaint_pixel_format() {
        let preview = vec![1u8; 4];
        let meta = frame_meta_from_bgra_preview(
            "https://example.com",
            10,
            10,
            &preview,
            1,
            1,
            OsrPipeline::CefOnpaint,
        );
        assert_eq!(meta.pixel_format, "bgra8_cef_onpaint");
    }

    #[test]
    fn ud14_bump_paint_tick_changes_checksum() {
        let a = mock_osr_for_url("https://example.com/", 800, 600, OsrPipeline::Mock);
        let b = mock_osr_for_url("https://example.com/", 800, 600, OsrPipeline::Mock);
        assert_ne!(a.checksum_hex, b.checksum_hex);
    }
}
