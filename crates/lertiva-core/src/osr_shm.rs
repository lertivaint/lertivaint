//! POSIX shm spike for full-resolution BGRA (avoids giant base64 IPC).

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 4] = b"LVOS";
const VERSION: u8 = 1;
const HEADER_LEN: usize = 13;

/// LVOS header + BGRA bytes (shm, memfd spike).
pub fn pack_lvos(width: u32, height: u32, bgra: &[u8]) -> std::io::Result<Vec<u8>> {
    let expected = u64::from(width) * u64::from(height) * 4;
    if u64::try_from(bgra.len()).unwrap_or(0) != expected {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "bgra length mismatch",
        ));
    }
    if expected > max_bytes() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "frame exceeds LERTIVAINT_OSR_SHM_MAX_BYTES",
        ));
    }
    let mut out = Vec::with_capacity(HEADER_LEN + bgra.len());
    out.extend_from_slice(MAGIC);
    out.push(VERSION);
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.extend_from_slice(bgra);
    Ok(out)
}

pub fn unpack_lvos(data: &[u8]) -> std::io::Result<(u32, u32, Vec<u8>)> {
    if data.len() < HEADER_LEN {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "truncated shm header",
        ));
    }
    if &data[0..4] != MAGIC {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "bad magic",
        ));
    }
    if data[4] != VERSION {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "unsupported version",
        ));
    }
    let width = u32::from_le_bytes(data[5..9].try_into().unwrap());
    let height = u32::from_le_bytes(data[9..13].try_into().unwrap());
    let expected =
        HEADER_LEN + usize::try_from(width).unwrap_or(0) * usize::try_from(height).unwrap_or(0) * 4;
    if data.len() != expected {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "size mismatch",
        ));
    }
    Ok((width, height, data[HEADER_LEN..].to_vec()))
}

pub fn enabled() -> bool {
    std::env::var("LERTIVAINT_OSR_SHM")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// macOS vitrin: renderer ve shell aynı dizini kullanmalı (`validate_shm_path`).
#[cfg(target_os = "macos")]
pub fn macos_product_shm_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library/Application Support/lertivaint/osr-shm"))
}

#[cfg(not(target_os = "macos"))]
pub fn macos_product_shm_dir() -> Option<PathBuf> {
    None
}

/// Tam çözünürlük OSR dosyası — masaüstü + renderer alt süreci.
pub fn apply_product_osr_shm_env_if_unset() {
    if std::env::var("LERTIVAINT_OSR_SHM").is_err() {
        std::env::set_var("LERTIVAINT_OSR_SHM", "1");
    }
    if std::env::var("LERTIVAINT_OSR_SHM_DIR").is_err() {
        if let Some(dir) = macos_product_shm_dir() {
            std::env::set_var("LERTIVAINT_OSR_SHM_DIR", dir);
        }
    }
}

fn default_shm_dir() -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        PathBuf::from("/dev/shm")
    }
    #[cfg(not(target_os = "linux"))]
    {
        macos_product_shm_dir().unwrap_or_else(|| std::env::temp_dir().join("lertivaint-osr-shm"))
    }
}

fn shm_dir() -> PathBuf {
    std::env::var("LERTIVAINT_OSR_SHM_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| default_shm_dir())
}

fn max_bytes() -> u64 {
    std::env::var("LERTIVAINT_OSR_SHM_MAX_BYTES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(16 * 1024 * 1024)
}

/// Write BGRA frame; returns absolute path.
pub fn write_bgra(tab_id: u32, width: u32, height: u32, bgra: &[u8]) -> std::io::Result<String> {
    let packed = pack_lvos(width, height, bgra)?;
    fs::create_dir_all(shm_dir())?;
    let path = shm_dir().join(format!("lertivaint-osr-{tab_id}.bgra"));
    let mut file = File::create(&path)?;
    file.write_all(&packed)?;
    file.flush()?;
    Ok(path.display().to_string())
}

/// Read frame written by `write_bgra` (desktop / tests).
pub fn read_bgra(path: &str) -> std::io::Result<(u32, u32, Vec<u8>)> {
    let path = Path::new(path);
    validate_shm_path(path)?;
    let data = fs::read(path)?;
    unpack_lvos(&data)
}

/// Nearest-neighbor downscale (OSR display / IPC budget).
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
    if src.len() != expected || dst_w == 0 || dst_h == 0 {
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

/// Fit inside `max_w`×`max_h` preserving aspect (for Tauri IPC).
pub fn downscale_bgra_fit(
    bgra: &[u8],
    width: u32,
    height: u32,
    max_w: u32,
    max_h: u32,
) -> Option<(u32, u32, Vec<u8>)> {
    if width == 0 || height == 0 {
        return None;
    }
    if width <= max_w && height <= max_h {
        return Some((width, height, bgra.to_vec()));
    }
    let scale = (f64::from(max_w) / f64::from(width)).min(f64::from(max_h) / f64::from(height));
    let dw = (f64::from(width) * scale).round().max(1.0) as u32;
    let dh = (f64::from(height) * scale).round().max(1.0) as u32;
    let scaled = downscale_bgra_nearest(bgra, width, height, dw, dh)?;
    Some((dw, dh, scaled))
}

/// Share of pixels that look empty (nearly transparent or RGB near zero).
pub fn blank_pixel_ratio(bgra: &[u8]) -> f64 {
    if bgra.len() < 4 {
        return 1.0;
    }
    let pixels = bgra.len() / 4;
    if pixels == 0 {
        return 1.0;
    }
    let step = if pixels > 40_000 { 16 } else { 1 };
    let mut blank = 0u64;
    let mut sampled = 0u64;
    let mut i = 0;
    while i < pixels {
        let s = i * 4;
        let b = bgra[s];
        let g = bgra[s + 1];
        let r = bgra[s + 2];
        let a = bgra[s + 3];
        sampled += 1;
        if a < 8 || (r < 12 && g < 12 && b < 12) {
            blank += 1;
        }
        i += step;
    }
    blank as f64 / sampled as f64
}

pub fn validate_shm_path(path: &Path) -> std::io::Result<()> {
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "bad path"))?;
    if !name.starts_with("lertivaint-osr-") || !name.ends_with(".bgra") {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "path not allowed",
        ));
    }
    let canonical = path.canonicalize()?;
    let dir = shm_dir().canonicalize().unwrap_or_else(|_| shm_dir());
    if !canonical.starts_with(&dir) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "path outside shm dir",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::ENV_LOCK;
    use std::env;

    #[test]
    fn product_shm_dir_under_application_support() {
        if macos_product_shm_dir().is_none() {
            return;
        }
        let _lock = ENV_LOCK.lock().expect("env lock");
        let home = env::temp_dir().join(format!("lertivaint-home-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&home);
        env::set_var("HOME", home.display().to_string());
        env::remove_var("LERTIVAINT_OSR_SHM_DIR");
        apply_product_osr_shm_env_if_unset();
        let dir = env::var("LERTIVAINT_OSR_SHM_DIR").expect("shm dir");
        assert!(dir.contains("lertivaint/osr-shm"));
        env::remove_var("HOME");
        env::remove_var("LERTIVAINT_OSR_SHM_DIR");
        env::remove_var("LERTIVAINT_OSR_SHM");
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn downscale_fit_reduces_dimensions() {
        let bgra = vec![255u8; 4 * 8 * 8];
        let (w, h, out) =
            downscale_bgra_fit(&bgra, 8, 8, 4, 4).expect("downscale");
        assert_eq!((w, h), (4, 4));
        assert_eq!(out.len(), 4 * 4 * 4);
    }

    #[test]
    fn blank_ratio_detects_black_frame() {
        let bgra = vec![0u8; 4 * 16 * 16];
        assert!(blank_pixel_ratio(&bgra) > 0.99);
        let white = vec![255u8; 4 * 4];
        assert!(blank_pixel_ratio(&white) < 0.01);
    }

    #[test]
    fn roundtrip_under_tmp() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        let tmp = env::temp_dir().join(format!("lertivaint-shm-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        env::set_var("LERTIVAINT_OSR_SHM_DIR", tmp.display().to_string());
        let bgra = vec![0u8, 1, 2, 255];
        let path = write_bgra(99, 1, 1, &bgra).expect("write");
        let (w, h, got) = read_bgra(&path).expect("read");
        assert_eq!((w, h), (1, 1));
        assert_eq!(got, bgra);
        env::remove_var("LERTIVAINT_OSR_SHM_DIR");
        let _ = std::fs::remove_dir_all(tmp);
    }
}
