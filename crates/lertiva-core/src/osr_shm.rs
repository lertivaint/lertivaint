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
    if std::env::var("LERTIVAINT_OSR_SHM_MAX_BYTES").is_err() {
        let budget = product_shm_byte_budget().max(16 * 1024 * 1024);
        std::env::set_var("LERTIVAINT_OSR_SHM_MAX_BYTES", budget.to_string());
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

/// Logical view + device scale → estimated CEF `OnPaint` byte length (BGRA).
pub fn estimated_paint_bytes(view_w: u32, view_h: u32, device_scale: f32) -> u64 {
    let (pw, ph) = paint_pixel_dims(view_w, view_h, device_scale);
    u64::from(pw)
        .saturating_mul(u64::from(ph))
        .saturating_mul(4)
}

/// Device pixel grid for CEF `OnPaint` (DIP × DPR).
pub fn paint_pixel_dims(view_w: u32, view_h: u32, device_scale: f32) -> (u32, u32) {
    let scale = device_scale.clamp(1.0, 3.0);
    let pw = (f64::from(view_w) * f64::from(scale)).round().max(1.0) as u32;
    let ph = (f64::from(view_h) * f64::from(scale)).round().max(1.0) as u32;
    (pw, ph)
}

/// Live frame (LVOS header or IPC) matches shell viewport within slack.
pub fn frame_matches_viewport(
    frame_w: u32,
    frame_h: u32,
    view_w: u32,
    view_h: u32,
    device_scale: f32,
    slack_px: u32,
) -> bool {
    if view_w == 0 || view_h == 0 {
        return false;
    }
    let (ew, eh) = paint_pixel_dims(view_w, view_h, device_scale);
    frame_w.abs_diff(ew) <= slack_px && frame_h.abs_diff(eh) <= slack_px
}

/// Parse production OSR view env (matches CEF shim + bridge defaults).
pub fn view_dims_from_env() -> (u32, u32, f32) {
    let view_w = std::env::var("LERTIVAINT_OSR_VIEW_WIDTH")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(1280)
        .clamp(640, 2560);
    let view_h = std::env::var("LERTIVAINT_OSR_VIEW_HEIGHT")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(720)
        .clamp(480, 1600);
    #[cfg(target_os = "macos")]
    let mut scale = 2.0f32;
    #[cfg(not(target_os = "macos"))]
    let mut scale = 1.0f32;
    if let Ok(s) = std::env::var("LERTIVAINT_OSR_DEVICE_SCALE") {
        if let Ok(v) = s.parse::<f32>() {
            scale = v;
        }
    }
    scale = scale.clamp(1.0, 3.0);
    (view_w, view_h, scale)
}

/// SHM budget for full frames (10% headroom over paint estimate).
pub fn product_shm_byte_budget() -> u64 {
    let (w, h, scale) = view_dims_from_env();
    let paint = estimated_paint_bytes(w, h, scale);
    paint.saturating_mul(11).saturating_div(10)
}

fn max_bytes() -> u64 {
    if let Ok(v) = std::env::var("LERTIVAINT_OSR_SHM_MAX_BYTES") {
        if let Ok(n) = v.parse::<u64>() {
            return n.max(1024 * 1024);
        }
    }
    const LEGACY_DEFAULT: u64 = 16 * 1024 * 1024;
    product_shm_byte_budget().max(LEGACY_DEFAULT)
}

/// Downscale BGRA in-place budget when CEF delivers a frame larger than SHM max.
pub fn fit_bgra_to_shm_budget(width: u32, height: u32, bgra: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let expected = u64::from(width) * u64::from(height) * 4;
    if expected <= max_bytes() {
        return Some((width, height, bgra.to_vec()));
    }
    let budget = max_bytes();
    let max_pixels = budget / 4;
    let scale = (max_pixels as f64 / expected as f64).sqrt();
    let dw = (f64::from(width) * scale).floor().max(1.0) as u32;
    let dh = (f64::from(height) * scale).floor().max(1.0) as u32;
    downscale_bgra_fit(bgra, width, height, dw, dh)
}

/// Default on-disk LVOS path for a tab (`lertivaint-osr-{tab_id}.bgra`).
pub fn lvos_path_for_tab(tab_id: u32) -> String {
    shm_dir()
        .join(format!("lertivaint-osr-{tab_id}.bgra"))
        .display()
        .to_string()
}

/// IPC sometimes omits `osr_full_shm_path` (paint_tick, fd-only tick); read existing LVOS.
pub fn try_read_lvos_tab(tab_id: u32) -> Option<(String, u32, u32)> {
    if !enabled() {
        return None;
    }
    let path = lvos_path_for_tab(tab_id);
    match read_bgra(&path) {
        Ok((w, h, _)) if w > 0 && h > 0 => Some((path, w, h)),
        _ => None,
    }
}

/// Sekme kapanınca disk LVOS kaldır (çoklu sekme bellek / yanlış path probe).
pub fn remove_lvos_for_tab(tab_id: u32) -> std::io::Result<bool> {
    if !enabled() {
        return Ok(false);
    }
    let path = shm_dir().join(format!("lertivaint-osr-{tab_id}.bgra"));
    if !path.exists() {
        return Ok(false);
    }
    validate_shm_path(&path)?;
    fs::remove_file(path)?;
    Ok(true)
}

/// Write BGRA frame; returns absolute path.
pub fn write_bgra(
    tab_id: u32,
    width: u32,
    height: u32,
    bgra: &[u8],
) -> std::io::Result<(String, u32, u32)> {
    let (width, height, bgra) = fit_bgra_to_shm_budget(width, height, bgra).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "osr frame downscale failed",
        )
    })?;
    let packed = pack_lvos(width, height, &bgra)?;
    fs::create_dir_all(shm_dir())?;
    let path = shm_dir().join(format!("lertivaint-osr-{tab_id}.bgra"));
    let mut file = File::create(&path)?;
    file.write_all(&packed)?;
    file.flush()?;
    Ok((path.display().to_string(), width, height))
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

/// SHM → canvas read limits: keep native frame pixels when already within cap (no extra resample).
pub fn display_read_max(frame_w: u32, frame_h: u32, cap_w: u32, cap_h: u32) -> (u32, u32) {
    let cap_w = cap_w.clamp(64, 2560);
    let cap_h = cap_h.clamp(64, 1600);
    if frame_w > 0 && frame_h > 0 && frame_w <= cap_w && frame_h <= cap_h {
        return (frame_w, frame_h);
    }
    (cap_w, cap_h)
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
    fn product_shm_budget_covers_retina_default_view() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_OSR_VIEW_WIDTH", "1536");
        env::set_var("LERTIVAINT_OSR_VIEW_HEIGHT", "864");
        env::set_var("LERTIVAINT_OSR_DEVICE_SCALE", "2");
        env::remove_var("LERTIVAINT_OSR_SHM_MAX_BYTES");
        let budget = product_shm_byte_budget();
        let paint = estimated_paint_bytes(1536, 864, 2.0);
        assert!(budget >= paint);
        let huge = vec![0u8; paint as usize];
        let fitted = fit_bgra_to_shm_budget(3072, 1728, &huge).expect("fit");
        assert!(fitted.0 <= 3072);
        assert!(fitted.2.len() as u64 <= budget);
        env::remove_var("LERTIVAINT_OSR_VIEW_WIDTH");
        env::remove_var("LERTIVAINT_OSR_VIEW_HEIGHT");
        env::remove_var("LERTIVAINT_OSR_DEVICE_SCALE");
    }

    #[test]
    fn frame_matches_viewport_within_slack() {
        assert!(frame_matches_viewport(2560, 1440, 1280, 720, 2.0, 8));
        assert!(!frame_matches_viewport(1200, 598, 1280, 720, 2.0, 8));
    }

    #[test]
    fn display_read_max_keeps_frame_when_within_cap() {
        assert_eq!(display_read_max(1200, 800, 2560, 1600), (1200, 800));
        assert_eq!(display_read_max(3000, 800, 2560, 1600), (2560, 1600));
    }

    #[test]
    fn downscale_fit_reduces_dimensions() {
        let bgra = vec![255u8; 4 * 8 * 8];
        let (w, h, out) = downscale_bgra_fit(&bgra, 8, 8, 4, 4).expect("downscale");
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
        let (path, _, _) = write_bgra(99, 1, 1, &bgra).expect("write");
        let (w, h, got) = read_bgra(&path).expect("read");
        assert_eq!((w, h), (1, 1));
        assert_eq!(got, bgra);
        env::remove_var("LERTIVAINT_OSR_SHM_DIR");
        let _ = std::fs::remove_dir_all(tmp);
    }

    #[test]
    fn try_read_lvos_tab_finds_written_file() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        let tmp = env::temp_dir().join(format!("lertivaint-shm-tab-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        env::set_var("LERTIVAINT_OSR_SHM", "1");
        env::set_var("LERTIVAINT_OSR_SHM_DIR", tmp.display().to_string());
        let bgra = vec![11u8; 4 * 2 * 2];
        write_bgra(3, 2, 2, &bgra).expect("write");
        let got = try_read_lvos_tab(3).expect("tab lvos");
        assert_eq!(got.1, 2);
        assert_eq!(got.2, 2);
        assert!(got.0.contains("lertivaint-osr-3.bgra"));
        env::remove_var("LERTIVAINT_OSR_SHM");
        env::remove_var("LERTIVAINT_OSR_SHM_DIR");
        let _ = std::fs::remove_dir_all(tmp);
    }

    #[test]
    fn remove_lvos_for_tab_deletes_file() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        let tmp = env::temp_dir().join(format!("lertivaint-shm-rm-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        env::set_var("LERTIVAINT_OSR_SHM", "1");
        env::set_var("LERTIVAINT_OSR_SHM_DIR", tmp.display().to_string());
        let bgra = vec![7u8; 4];
        write_bgra(5, 1, 1, &bgra).expect("write");
        assert!(remove_lvos_for_tab(5).expect("removed"));
        assert!(try_read_lvos_tab(5).is_none());
        assert!(!remove_lvos_for_tab(5).expect("noop"));
        env::remove_var("LERTIVAINT_OSR_SHM");
        env::remove_var("LERTIVAINT_OSR_SHM_DIR");
        let _ = std::fs::remove_dir_all(tmp);
    }

    #[test]
    fn rewrite_lvos_replaces_header_on_resize() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        let tmp = env::temp_dir().join(format!("lertivaint-shm-resize-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        env::set_var("LERTIVAINT_OSR_SHM_DIR", tmp.display().to_string());
        env::set_var(
            "LERTIVAINT_OSR_SHM_MAX_BYTES",
            (64 * 1024 * 1024).to_string(),
        );
        let small = vec![9u8; 4 * 10 * 10];
        let (path, w1, h1) = write_bgra(1, 10, 10, &small).expect("small");
        assert_eq!((w1, h1), (10, 10));
        let large = vec![7u8; 4 * 40 * 30];
        let (path2, w2, h2) = write_bgra(1, 40, 30, &large).expect("large");
        assert_eq!(path, path2);
        assert_eq!((w2, h2), (40, 30));
        let (rw, rh, _) = read_bgra(&path).expect("read");
        assert_eq!((rw, rh), (40, 30));
        env::remove_var("LERTIVAINT_OSR_SHM_DIR");
        env::remove_var("LERTIVAINT_OSR_SHM_MAX_BYTES");
        let _ = std::fs::remove_dir_all(tmp);
    }
}
