//! SCM_RIGHTS + memfd transfer for OSR LVOS payloads (Linux).

#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use std::io;

/// `LERTIVAINT_OSR_FD_MEMFD=0` disables memfd and uses length-prefixed stream (ADR-016 phase-1).
pub fn memfd_enabled() -> bool {
    std::env::var("LERTIVAINT_OSR_FD_MEMFD")
        .map(|v| v != "0" && !v.eq_ignore_ascii_case("false"))
        .unwrap_or(true)
}

pub fn prime_scm_enabled() -> bool {
    std::env::var("LERTIVAINT_OSR_FD_PRIME_SCM")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn cef_fd_prime_scm_enabled() -> bool {
    std::env::var("LERTIVAINT_CEF_FD_PRIME_SCM")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn cef_scm_dmabuf_validate_enabled() -> bool {
    std::env::var("LERTIVAINT_CEF_SCM_DMABUF_VALIDATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

static LAST_SCM_DMABUF_VALIDATE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

pub fn last_cef_scm_dmabuf_validate_status() -> Option<String> {
    LAST_SCM_DMABUF_VALIDATE.lock().ok()?.clone()
}

fn record_scm_dmabuf_validate(label: String) {
    if let Ok(mut g) = LAST_SCM_DMABUF_VALIDATE.lock() {
        *g = Some(label);
    }
}

pub fn raw_bgra_fd_enabled() -> bool {
    std::env::var("LERTIVAINT_OSR_FD_RAW_BGRA")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::io::{Read, Write};
    use std::os::unix::io::{AsRawFd, FromRawFd, IntoRawFd, RawFd};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::slice;

    use crate::osr_shm;

    fn memfd_create(name: &str) -> io::Result<RawFd> {
        let cname = std::ffi::CString::new(name)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e.to_string()))?;
        let fd = unsafe { libc::memfd_create(cname.as_ptr(), libc::MFD_CLOEXEC) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(fd)
    }

    fn send_fd(stream: &UnixStream, fd: RawFd) -> io::Result<()> {
        let dummy = [0u8; 1];
        let mut iov = libc::iovec {
            iov_base: dummy.as_ptr() as *mut libc::c_void,
            iov_len: dummy.len(),
        };
        let mut msg: libc::msghdr = unsafe { std::mem::zeroed() };
        msg.msg_iov = &mut iov as *mut libc::iovec;
        msg.msg_iovlen = 1;
        let fd_i = fd as libc::c_int;
        let fd_sz = std::mem::size_of::<libc::c_int>() as libc::c_uint;
        let len = unsafe { libc::CMSG_SPACE(fd_sz) as usize };
        let mut buf = vec![0u8; len];
        msg.msg_control = buf.as_mut_ptr() as *mut libc::c_void;
        msg.msg_controllen = len as _;
        let cmsg = unsafe { libc::CMSG_FIRSTHDR(&msg) };
        if cmsg.is_null() {
            return Err(io::Error::other("CMSG_FIRSTHDR missing"));
        }
        unsafe {
            (*cmsg).cmsg_level = libc::SOL_SOCKET;
            (*cmsg).cmsg_type = libc::SCM_RIGHTS;
            (*cmsg).cmsg_len = libc::CMSG_LEN(fd_sz) as _;
            let data = libc::CMSG_DATA(cmsg) as *mut libc::c_int;
            data.write(fd_i);
        }
        let sent = unsafe { libc::sendmsg(stream.as_raw_fd(), &msg, 0) };
        if sent < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    fn recv_fd(stream: &mut UnixStream) -> io::Result<RawFd> {
        let mut dummy = [0u8; 1];
        let mut iov = libc::iovec {
            iov_base: dummy.as_mut_ptr() as *mut libc::c_void,
            iov_len: dummy.len(),
        };
        let fd_sz = std::mem::size_of::<libc::c_int>() as libc::c_uint;
        let len = unsafe { libc::CMSG_SPACE(fd_sz) as usize };
        let mut buf = vec![0u8; len];
        let mut msg: libc::msghdr = unsafe { std::mem::zeroed() };
        msg.msg_iov = &mut iov;
        msg.msg_iovlen = 1;
        msg.msg_control = buf.as_mut_ptr() as *mut libc::c_void;
        msg.msg_controllen = len as _;
        let got = unsafe { libc::recvmsg(stream.as_raw_fd(), &mut msg, 0) };
        if got < 0 {
            return Err(io::Error::last_os_error());
        }
        let cmsg = unsafe { libc::CMSG_FIRSTHDR(&msg) };
        if cmsg.is_null() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "missing SCM_RIGHTS",
            ));
        }
        let data = unsafe { libc::CMSG_DATA(cmsg) as *const libc::c_int };
        let fd = unsafe { data.read() };
        if fd < 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid memfd fd",
            ));
        }
        Ok(fd as RawFd)
    }

    fn mmap_ro(fd: RawFd, len: usize) -> io::Result<*const u8> {
        let ptr = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                len,
                libc::PROT_READ,
                libc::MAP_SHARED,
                fd as libc::c_int,
                0,
            )
        };
        if ptr == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        Ok(ptr as *const u8)
    }

    fn munmap(ptr: *const u8, len: usize) {
        unsafe {
            libc::munmap(ptr as *mut libc::c_void, len);
        }
    }

    pub fn send_raw_bgra_fd(tab_id: u32, width: u32, height: u32, fd: RawFd) -> io::Result<()> {
        let mut stream = UnixStream::connect(crate::osr_fd::socket_path())?;
        let meta = tab_id
            .to_le_bytes()
            .into_iter()
            .chain(width.to_le_bytes())
            .chain(height.to_le_bytes())
            .collect::<Vec<u8>>();
        stream.write_all(&meta)?;
        send_fd(&stream, fd)?;
        stream.flush()?;
        Ok(())
    }

    pub fn send_cef_prime_fd(tab_id: u32, width: u32, height: u32, fd: RawFd) -> io::Result<()> {
        crate::osr_dmabuf::validate_drm_prime_fd(fd)?;
        send_raw_bgra_fd(tab_id, width, height, fd)
    }

    pub fn send_frame_memfd(tab_id: u32, width: u32, height: u32, bgra: &[u8]) -> io::Result<()> {
        let payload = osr_shm::pack_lvos(width, height, bgra)?;
        let memfd = memfd_create("lertivaint-osr")?;
        let mut file = unsafe { std::fs::File::from_raw_fd(memfd) };
        file.set_len(payload.len() as u64)?;
        file.write_all(&payload)?;
        let memfd = file.into_raw_fd();
        let mut stream = UnixStream::connect(crate::osr_fd::socket_path())?;
        let meta = tab_id
            .to_le_bytes()
            .into_iter()
            .chain(width.to_le_bytes())
            .chain(height.to_le_bytes())
            .collect::<Vec<u8>>();
        stream.write_all(&meta)?;
        send_fd(&stream, memfd)?;
        stream.flush()?;
        unsafe {
            libc::close(memfd);
        }
        Ok(())
    }

    pub fn accept_materialize_memfd(listener: &UnixListener) -> io::Result<(u32, String)> {
        let (mut stream, _) = listener.accept()?;
        let mut meta = [0u8; crate::osr_fd::META_LEN];
        stream.read_exact(&mut meta)?;
        let tab_id = u32::from_le_bytes(meta[0..4].try_into().unwrap());
        let width = u32::from_le_bytes(meta[4..8].try_into().unwrap());
        let height = u32::from_le_bytes(meta[8..12].try_into().unwrap());
        let body_len =
            usize::try_from(width).unwrap_or(0) * usize::try_from(height).unwrap_or(0) * 4;
        let memfd = recv_fd(&mut stream)?;
        if super::cef_scm_dmabuf_validate_enabled() && super::cef_fd_prime_scm_enabled() {
            match crate::osr_dmabuf::validate_drm_prime_fd(memfd) {
                Ok(()) => {
                    record_scm_dmabuf_validate("cef_scm_dmabuf_validate_ok".into());
                    if crate::osr_dmabuf::cef_scm_wgpu_e2e_active() {
                        crate::osr_dmabuf::record_cef_scm_wgpu_e2e_hop(
                            "browser_scm_recv_validated",
                        );
                    }
                }
                Err(e) => record_scm_dmabuf_validate(format!("cef_scm_dmabuf_validate_err:{e}")),
            }
        }
        let (w, h, bgra) = if super::raw_bgra_fd_enabled() {
            let ptr = mmap_ro(memfd, body_len)?;
            let slice = unsafe { slice::from_raw_parts(ptr, body_len) };
            let bgra = slice.to_vec();
            munmap(ptr, body_len);
            (width, height, bgra)
        } else {
            let lvos_len = body_len.saturating_add(13);
            let ptr = mmap_ro(memfd, lvos_len)?;
            let slice = unsafe { slice::from_raw_parts(ptr, lvos_len) };
            let unpacked = osr_shm::unpack_lvos(slice)?;
            munmap(ptr, lvos_len);
            debug_assert_eq!((unpacked.0, unpacked.1), (width, height));
            unpacked
        };
        unsafe {
            libc::close(memfd);
        }
        let (path, _, _) = osr_shm::write_bgra(tab_id, w, h, &bgra)?;
        Ok((tab_id, path))
    }
}

#[cfg(target_os = "linux")]
pub use linux::{accept_materialize_memfd, send_cef_prime_fd, send_frame_memfd, send_raw_bgra_fd};

#[cfg(not(target_os = "linux"))]
pub fn send_raw_bgra_fd(_tab_id: u32, _width: u32, _height: u32, _fd: i32) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "raw bgra fd OSR is Linux-only",
    ))
}

#[cfg(not(target_os = "linux"))]
pub fn send_cef_prime_fd(_tab_id: u32, _width: u32, _height: u32, _fd: i32) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "cef prime scm is Linux-only",
    ))
}

#[cfg(not(target_os = "linux"))]
pub fn send_frame_memfd(_tab_id: u32, _width: u32, _height: u32, _bgra: &[u8]) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "memfd OSR is Linux-only",
    ))
}

#[cfg(not(target_os = "linux"))]
pub fn accept_materialize_memfd(
    _listener: &crate::osr_fd::OsrFdListener,
) -> io::Result<(u32, String)> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "memfd OSR is Linux-only",
    ))
}
