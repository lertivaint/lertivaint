//! DMA-BUF / GPU texture handle spike — memfd PRIME staging on Linux.

use std::io;

/// DRM fourcc `ABGR8888` (little-endian), matches BGRA byte order in LVOS.
pub const DRM_FORMAT_ABGR8888: u32 = u32::from_le_bytes(*b"AR24");

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DmaBufMemfdExport {
    pub width: u32,
    pub height: u32,
    pub drm_fourcc: u32,
    pub stride: u32,
    pub memfd: i32,
    pub byte_len: u64,
    /// Dev spike: memfd holds LVOS bytes until GPU importer lands.
    pub import_status: String,
}

pub fn enabled() -> bool {
    std::env::var("LERTIVAINT_OSR_DMABUF")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// GPU upload reads BGRA via memfd mmap (external to shm file path).
pub fn external_memfd_gpu_enabled() -> bool {
    std::env::var("LERTIVAINT_OSR_GPU_MEMFD")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Request DRM PRIME zero-copy path when a real dma-buf fd is available (memfd falls back).
pub fn zero_copy_enabled() -> bool {
    std::env::var("LERTIVAINT_OSR_DMABUF_ZERO_COPY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Treat exported memfd as DRM PRIME fd stand-in until CEF provides a real dma-buf fd.
pub fn fd_stand_in_enabled() -> bool {
    std::env::var("LERTIVAINT_OSR_DMABUF_FD")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

fn import_status_for_export() -> String {
    if zero_copy_enabled() && fd_stand_in_enabled() {
        "prime_fd_zero_copy_stand_in".into()
    } else if zero_copy_enabled() {
        "prime_fd_zero_copy_pending_cef".into()
    } else {
        "memfd_prime_ready".into()
    }
}

/// Map sealed memfd LVOS export and extract BGRA payload (Linux).
pub fn bgra_from_memfd_export(export: &DmaBufMemfdExport) -> io::Result<(u32, u32, Vec<u8>)> {
    #[cfg(target_os = "linux")]
    {
        linux::bgra_from_memfd_export(export)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = export;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "memfd mmap is Linux-only",
        ))
    }
}

/// Hint string for logs / IPC when `LERTIVAINT_OSR_DMABUF=1`.
pub fn handle_hint(width: u32, height: u32) -> String {
    format!(
        "dmabuf:abgr8888:{width}x{height}:fourcc={:#x}:pending",
        DRM_FORMAT_ABGR8888
    )
}

/// Read LVOS shm and duplicate into a sealed memfd for PRIME-style import (Linux).
pub fn export_from_shm_path(path: &str) -> io::Result<DmaBufMemfdExport> {
    let (width, height, bgra) = crate::osr_shm::read_bgra(path)?;
    export_bgra_memfd(width, height, &bgra)
}

pub fn export_bgra_memfd(width: u32, height: u32, bgra: &[u8]) -> io::Result<DmaBufMemfdExport> {
    let stride = width
        .checked_mul(4)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "stride overflow"))?;
    #[cfg(target_os = "linux")]
    {
        linux::export_bgra_memfd(width, height, stride, bgra)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (width, height, stride, bgra);
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "DMA-BUF memfd export is Linux-only",
        ))
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{DmaBufMemfdExport, DRM_FORMAT_ABGR8888};
    use crate::osr_shm;
    use std::ffi::CString;
    use std::io::Write;
    use std::os::unix::io::{AsRawFd, FromRawFd, IntoRawFd};

    pub fn export_bgra_memfd(
        width: u32,
        height: u32,
        stride: u32,
        bgra: &[u8],
    ) -> std::io::Result<DmaBufMemfdExport> {
        let payload = osr_shm::pack_lvos(width, height, bgra)?;
        let name = CString::new("lertivaint-osr-dmabuf")
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e.to_string()))?;
        let raw = unsafe {
            libc::memfd_create(name.as_ptr(), libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING)
        };
        if raw < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut file = unsafe { std::fs::File::from_raw_fd(raw) };
        file.set_len(payload.len() as u64)?;
        file.write_all(&payload)?;
        let _ = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_ADD_SEALS, libc::F_SEAL_WRITE) };
        let memfd = file.into_raw_fd();
        Ok(DmaBufMemfdExport {
            width,
            height,
            drm_fourcc: DRM_FORMAT_ABGR8888,
            stride,
            memfd,
            byte_len: payload.len() as u64,
            import_status: super::import_status_for_export(),
        })
    }

    pub fn bgra_from_memfd_export(
        export: &DmaBufMemfdExport,
    ) -> std::io::Result<(u32, u32, Vec<u8>)> {
        use std::slice;
        let len = usize::try_from(export.byte_len).map_err(|_| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "byte_len overflow")
        })?;
        let ptr = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                len,
                libc::PROT_READ,
                libc::MAP_SHARED,
                export.memfd,
                0,
            )
        };
        if ptr == libc::MAP_FAILED {
            return Err(std::io::Error::last_os_error());
        }
        let data = unsafe { slice::from_raw_parts(ptr as *const u8, len) };
        let result = osr_shm::unpack_lvos(data);
        unsafe {
            libc::munmap(ptr, len);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::osr_shm;
    use crate::test_util::ENV_LOCK;
    use std::env;

    #[test]
    fn drm_fourcc_matches_abgr() {
        assert_eq!(DRM_FORMAT_ABGR8888, 0x34325241); // 'AR24'
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn export_memfd_from_shm_roundtrip() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        let tmp = env::temp_dir().join(format!("lertivaint-dmabuf-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        env::set_var("LERTIVAINT_OSR_SHM_DIR", tmp.to_string_lossy().to_string());
        let bgra = vec![1u8, 2, 3, 255, 4, 5, 6, 255];
        let path = osr_shm::write_bgra(7, 2, 1, &bgra).expect("write");
        let export = export_from_shm_path(&path).expect("export");
        assert_eq!(export.import_status, "memfd_prime_ready");
        assert_eq!((export.width, export.height), (2, 1));
        assert!(export.memfd >= 0);
        let (w, h, got) = bgra_from_memfd_export(&export).expect("mmap export");
        assert_eq!((w, h), (2, 1));
        assert_eq!(got, bgra);
        unsafe {
            libc::close(export.memfd);
        }
        env::remove_var("LERTIVAINT_OSR_SHM_DIR");
        let _ = std::fs::remove_dir_all(tmp);
    }

    #[test]
    fn zero_copy_stand_in_import_status() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_OSR_DMABUF_ZERO_COPY", "1");
        env::set_var("LERTIVAINT_OSR_DMABUF_FD", "1");
        assert_eq!(import_status_for_export(), "prime_fd_zero_copy_stand_in");
        env::remove_var("LERTIVAINT_OSR_DMABUF_ZERO_COPY");
        env::remove_var("LERTIVAINT_OSR_DMABUF_FD");
    }
}
