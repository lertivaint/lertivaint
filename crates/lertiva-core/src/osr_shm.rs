//! POSIX shm spike for full-resolution BGRA (avoids giant base64 IPC).

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 4] = b"LVOS";
const VERSION: u8 = 1;

pub fn enabled() -> bool {
    std::env::var("LERTIVAINT_OSR_SHM")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

fn shm_dir() -> PathBuf {
    std::env::var("LERTIVAINT_OSR_SHM_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/dev/shm"))
}

fn max_bytes() -> u64 {
    std::env::var("LERTIVAINT_OSR_SHM_MAX_BYTES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(16 * 1024 * 1024)
}

/// Write BGRA frame; returns absolute path.
pub fn write_bgra(tab_id: u32, width: u32, height: u32, bgra: &[u8]) -> std::io::Result<String> {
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
    fs::create_dir_all(shm_dir())?;
    let path = shm_dir().join(format!("lertivaint-osr-{tab_id}.bgra"));
    let mut file = File::create(&path)?;
    file.write_all(MAGIC)?;
    file.write_all(&[VERSION])?;
    file.write_all(&width.to_le_bytes())?;
    file.write_all(&height.to_le_bytes())?;
    file.write_all(bgra)?;
    file.flush()?;
    Ok(path.display().to_string())
}

/// Read frame written by `write_bgra` (desktop / tests).
pub fn read_bgra(path: &str) -> std::io::Result<(u32, u32, Vec<u8>)> {
    let path = Path::new(path);
    validate_shm_path(path)?;
    let data = fs::read(path)?;
    if data.len() < 13 {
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
        13 + usize::try_from(width).unwrap_or(0) * usize::try_from(height).unwrap_or(0) * 4;
    if data.len() != expected {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "size mismatch",
        ));
    }
    Ok((width, height, data[13..].to_vec()))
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
    use std::env;

    #[test]
    fn roundtrip_under_tmp() {
        let tmp = env::temp_dir();
        env::set_var("LERTIVAINT_OSR_SHM_DIR", tmp.display().to_string());
        let bgra = vec![0u8, 1, 2, 255];
        let path = write_bgra(99, 1, 1, &bgra).expect("write");
        let (w, h, got) = read_bgra(&path).expect("read");
        assert_eq!((w, h), (1, 1));
        assert_eq!(got, bgra);
        env::remove_var("LERTIVAINT_OSR_SHM_DIR");
    }
}
