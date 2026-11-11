//! Off-screen rendering metadata (CEF OSR plug-in point).

use std::hash::{Hash, Hasher};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OsrFrameMeta {
    pub pixel_format: String,
    pub byte_len: u64,
    pub checksum_hex: String,
}

/// Stub frame: BGRA-sized buffer checksum from URL until real CEF paint.
pub fn mock_osr_for_url(url: &str, width: u32, height: u32) -> OsrFrameMeta {
    let byte_len = u64::from(width) * u64::from(height) * 4;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    url.hash(&mut hasher);
    width.hash(&mut hasher);
    height.hash(&mut hasher);
    OsrFrameMeta {
        pixel_format: "bgra8_stub".into(),
        byte_len,
        checksum_hex: format!("{:016x}", hasher.finish()),
    }
}
