//! CEF off-screen rendering hook (spike): OnPaint → IPC preview fields.

use super::osr::{
    self, frame_meta_from_bgra_preview, preview_dimensions, OsrFrameMeta, OsrPipeline,
};

/// Called from CEF `OnPaint` with full-frame BGRA.
pub fn ingest_on_paint_bgra(
    url: &str,
    logical_width: u32,
    logical_height: u32,
    full_bgra: &[u8],
) -> OsrFrameMeta {
    ingest_on_paint_bgra_with_pipeline(
        url,
        logical_width,
        logical_height,
        full_bgra,
        OsrPipeline::CefOnpaint,
    )
}

pub fn ingest_on_paint_bgra_with_pipeline(
    url: &str,
    logical_width: u32,
    logical_height: u32,
    full_bgra: &[u8],
    pipeline: OsrPipeline,
) -> OsrFrameMeta {
    let (pw, ph) = preview_dimensions();
    let preview = osr::downscale_bgra_nearest(full_bgra, logical_width, logical_height, pw, ph)
        .unwrap_or_else(|| {
            osr::downscale_bgra_nearest(full_bgra, logical_width, logical_height, 1, 1)
                .unwrap_or_default()
        });
    frame_meta_from_bgra_preview(
        url,
        logical_width,
        logical_height,
        &preview,
        pw,
        ph,
        pipeline,
    )
}

/// CEF `OnAcceleratedPaint` hook (stand-in: validates fd + preview metadata until real shim).
#[allow(dead_code)]
pub fn ingest_accelerated_paint_fd_stub(
    url: &str,
    logical_width: u32,
    logical_height: u32,
    preview_bgra: &[u8],
    prime_fd: i32,
) -> Result<OsrFrameMeta, String> {
    lertiva_core::osr_dmabuf::validate_drm_prime_fd(prime_fd).map_err(|e| e.to_string())?;
    let (pw, ph) = preview_dimensions();
    Ok(frame_meta_from_bgra_preview(
        url,
        logical_width,
        logical_height,
        preview_bgra,
        pw,
        ph,
        OsrPipeline::CefOnpaint,
    ))
}

/// Until real OnPaint fires, derive a distinct preview from `cef_api_hash` (proves pipeline).
pub fn synthetic_paint_from_api_hash(
    url: &str,
    logical_width: u32,
    logical_height: u32,
    api_hash: i32,
) -> OsrFrameMeta {
    let mut full = Vec::with_capacity((logical_width * logical_height * 4) as usize);
    let seed = api_hash as u32;
    for y in 0..logical_height {
        for x in 0..logical_width {
            let t = x.wrapping_add(y).wrapping_add(seed.rotate_left(3)) % 256;
            full.push((t as u8).wrapping_add(10));
            full.push((t as u8).wrapping_add(50));
            full.push((t as u8).wrapping_add(180));
            full.push(255);
        }
    }
    ingest_on_paint_bgra_with_pipeline(
        url,
        logical_width,
        logical_height,
        &full,
        OsrPipeline::CefStub,
    )
}
