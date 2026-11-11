//! DMA-BUF / GPU texture handle spike — metadata only until DRM PRIME import lands.

/// DRM fourcc `ABGR8888` (little-endian), matches BGRA byte order in LVOS.
pub const DRM_FORMAT_ABGR8888: u32 = u32::from_le_bytes(*b"AR24");

pub fn enabled() -> bool {
    std::env::var("LERTIVAINT_OSR_DMABUF")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Hint string for logs / future IPC when `LERTIVAINT_OSR_DMABUF=1`.
pub fn handle_hint(width: u32, height: u32) -> String {
    format!(
        "dmabuf:abgr8888:{width}x{height}:fourcc={:#x}:pending",
        DRM_FORMAT_ABGR8888
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drm_fourcc_matches_abgr() {
        assert_eq!(DRM_FORMAT_ABGR8888, 0x34325241); // 'AR24'
    }
}
