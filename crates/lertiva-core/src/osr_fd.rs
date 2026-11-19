//! Cross-process OSR BGRA via Unix socket (Linux). Memfd + SCM_RIGHTS or length-prefixed LVOS.

use std::path::PathBuf;

#[cfg(target_os = "linux")]
pub(crate) const META_LEN: usize = 12;

pub use crate::osr_fd_memfd::memfd_enabled;

pub fn enabled() -> bool {
    std::env::var("LERTIVAINT_OSR_FD")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn socket_path() -> PathBuf {
    if let Ok(p) = std::env::var("LERTIVAINT_OSR_FD_SOCK") {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("TMPDIR").map(PathBuf::from))
        .unwrap_or_else(|_| std::env::temp_dir());
    let pid = std::process::id();
    base.join(format!("lertivaint-osr-fd-{pid}.sock"))
}

#[cfg(target_os = "linux")]
mod linux {
    use super::META_LEN;
    use crate::osr_shm;
    use std::fs;
    use std::io::{Read, Write};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::Path;

    pub fn send_frame(tab_id: u32, width: u32, height: u32, bgra: &[u8]) -> std::io::Result<()> {
        if crate::osr_fd_memfd::memfd_enabled() {
            return crate::osr_fd_memfd::send_frame_memfd(tab_id, width, height, bgra);
        }
        let payload = osr_shm::pack_lvos(width, height, bgra)?;
        let sock = super::socket_path();
        let mut stream = UnixStream::connect(&sock)?;
        let meta = tab_id
            .to_le_bytes()
            .into_iter()
            .chain(width.to_le_bytes())
            .chain(height.to_le_bytes())
            .collect::<Vec<u8>>();
        stream.write_all(&meta)?;
        stream.write_all(&payload)?;
        stream.flush()?;
        Ok(())
    }

    pub fn bind_listener(path: &Path) -> std::io::Result<UnixListener> {
        if path.exists() {
            let _ = fs::remove_file(path);
        }
        UnixListener::bind(path)
    }

    pub fn accept_materialize(listener: &UnixListener) -> std::io::Result<(u32, String)> {
        if crate::osr_fd_memfd::memfd_enabled() {
            return crate::osr_fd_memfd::accept_materialize_memfd(listener);
        }
        let (mut stream, _) = listener.accept()?;
        let mut meta = [0u8; META_LEN];
        stream.read_exact(&mut meta)?;
        let tab_id = u32::from_le_bytes(meta[0..4].try_into().unwrap());
        let width = u32::from_le_bytes(meta[4..8].try_into().unwrap());
        let height = u32::from_le_bytes(meta[8..12].try_into().unwrap());
        let body_len =
            13 + usize::try_from(width).unwrap_or(0) * usize::try_from(height).unwrap_or(0) * 4;
        let mut bytes = vec![0u8; body_len];
        stream.read_exact(&mut bytes)?;
        let (w, h, bgra) = osr_shm::unpack_lvos(&bytes)?;
        debug_assert_eq!((w, h), (width, height));
        let (path, _, _) = osr_shm::write_bgra(tab_id, w, h, &bgra)?;
        Ok((tab_id, path))
    }
}

/// Platform listener handle (Unix domain socket on Linux).
#[cfg(target_os = "linux")]
pub type OsrFdListener = std::os::unix::net::UnixListener;

#[cfg(not(target_os = "linux"))]
#[derive(Debug)]
pub struct OsrFdListener;

#[cfg(target_os = "linux")]
pub use linux::{accept_materialize, bind_listener, send_frame};

#[cfg(not(target_os = "linux"))]
pub fn send_frame(_tab_id: u32, _width: u32, _height: u32, _bgra: &[u8]) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "LERTIVAINT_OSR_FD is Linux-only",
    ))
}

#[cfg(not(target_os = "linux"))]
pub fn bind_listener(_path: &std::path::Path) -> std::io::Result<OsrFdListener> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "LERTIVAINT_OSR_FD is Linux-only",
    ))
}

#[cfg(not(target_os = "linux"))]
pub fn accept_materialize(_listener: &OsrFdListener) -> std::io::Result<(u32, String)> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "LERTIVAINT_OSR_FD is Linux-only",
    ))
}

#[cfg(test)]
#[cfg(target_os = "linux")]
mod tests {
    use super::*;
    use crate::osr_shm;
    use crate::test_util::ENV_LOCK;
    use std::env;
    use std::thread;

    #[test]
    fn unix_socket_roundtrip() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        let tmp = env::temp_dir().join(format!("lertivaint-fd-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        let sock = tmp.join("fd.sock");
        env::set_var("LERTIVAINT_OSR_FD_SOCK", sock.to_string_lossy().to_string());
        env::set_var("LERTIVAINT_OSR_SHM_DIR", tmp.to_string_lossy().to_string());
        env::remove_var("LERTIVAINT_OSR_FD_MEMFD");
        let listener = bind_listener(&sock).expect("bind");
        let handle = thread::spawn(move || accept_materialize(&listener).expect("accept"));
        let bgra = vec![10u8, 20, 30, 255];
        send_frame(42, 1, 1, &bgra).expect("send");
        let (tab_id, path) = handle.join().expect("join");
        assert_eq!(tab_id, 42);
        let (w, h, got) = osr_shm::read_bgra(&path).expect("read");
        assert_eq!((w, h), (1, 1));
        assert_eq!(got, bgra);
        env::remove_var("LERTIVAINT_OSR_FD_SOCK");
        env::remove_var("LERTIVAINT_OSR_SHM_DIR");
        let _ = std::fs::remove_dir_all(tmp);
    }
}
