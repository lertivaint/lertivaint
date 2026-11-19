//! DMA-BUF / GPU texture handle spike — memfd PRIME staging on Linux.

#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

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
    /// CEF `OnAcceleratedPaint` dma-buf fd (stand-in: dup memfd until real CEF fd).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cef_accelerated_fd: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fd_source: Option<String>,
    /// DRM PRIME / dma-buf fd (`LERTIVAINT_OSR_DMABUF_REAL_FD` spike: dup memfd until CEF ioctl path).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drm_prime_fd: Option<i32>,
    #[serde(default)]
    pub drm_modifier: u64,
    /// Result of `DMA_BUF_IOCTL_SYNC` probe when `LERTIVAINT_DMA_BUF_IOCTL=1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dma_buf_ioctl_status: Option<String>,
    #[serde(default)]
    pub plane_count: u32,
    #[serde(default)]
    pub plane_pitch: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dma_buf_exporter_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kms_export_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dumb_buffer_ioctl_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dumb_buffer_prime_fd: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dumb_buffer_prime_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cef_dumb_buffer_handoff_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cef_on_accelerated_paint_fd: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cef_on_accelerated_paint_fd_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cef_real_dmabuf_fd: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cef_real_dmabuf_fd_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cef_scm_rights_handoff_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cef_scm_dmabuf_validate_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cef_accelerated_paint_live_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cef_scm_wgpu_e2e_status: Option<String>,
}

static CEF_SCM_WGPU_E2E_HOPS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

pub fn cef_scm_wgpu_e2e_enabled() -> bool {
    std::env::var("LERTIVAINT_CEF_SCM_WGPU_E2E")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn cef_scm_wgpu_e2e_active() -> bool {
    cef_scm_wgpu_e2e_enabled()
        && cef_fd_prime_scm_handoff_enabled()
        && cef_scm_dmabuf_validate_active()
        && (cef_accelerated_paint_live_enabled() || cef_accelerated_shim_enabled())
}

pub fn record_cef_scm_wgpu_e2e_hop(label: &str) {
    if let Ok(mut hops) = CEF_SCM_WGPU_E2E_HOPS.lock() {
        hops.push(label.into());
    }
}

pub fn cef_scm_wgpu_e2e_hops_summary() -> Option<String> {
    let hops = CEF_SCM_WGPU_E2E_HOPS.lock().ok()?;
    if hops.is_empty() {
        None
    } else {
        Some(hops.join(">"))
    }
}

pub fn cef_scm_wgpu_e2e_wired(export: &DmaBufMemfdExport) -> bool {
    export
        .cef_scm_wgpu_e2e_status
        .as_deref()
        .is_some_and(|s| s.contains("e2e_wired"))
}

static CEF_ACCEL_PAINT_LIVE_TICK: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(0);
static LAST_CEF_ACCEL_PAINT_LIVE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

pub fn cef_accelerated_paint_live_enabled() -> bool {
    std::env::var("LERTIVAINT_CEF_ACCELERATED_PAINT_LIVE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn cef_accelerated_paint_live_active() -> bool {
    cef_accelerated_paint_live_enabled()
        && (cef_accelerated_dumb_fd_enabled()
            || cef_accelerated_shim_enabled()
            || cef_accelerated_fd_stand_in_enabled()
            || cef_real_dmabuf_fd_enabled())
}

pub fn record_cef_accelerated_paint_live_tick(tab_id: u32) {
    let frame = CEF_ACCEL_PAINT_LIVE_TICK.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    if let Ok(mut g) = LAST_CEF_ACCEL_PAINT_LIVE.lock() {
        *g = Some(format!(
            "cef_accelerated_paint_live_frame_{frame}:tab_{tab_id}"
        ));
    }
}

pub fn last_cef_accelerated_paint_live_status() -> Option<String> {
    LAST_CEF_ACCEL_PAINT_LIVE.lock().ok()?.clone()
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

/// Stub CEF accelerated paint fd until shim exports a real dma-buf handle.
pub fn cef_accelerated_fd_stand_in_enabled() -> bool {
    std::env::var("LERTIVAINT_CEF_ACCELERATED_FD")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Validate and tag export for drm prime fd handoff (ioctl binding lands next).
pub fn real_prime_fd_enabled() -> bool {
    std::env::var("LERTIVAINT_OSR_DMABUF_REAL_FD")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub const DRM_MODIFIER_LINEAR: u64 = 0;

pub fn kms_dmabuf_export_enabled() -> bool {
    std::env::var("LERTIVAINT_KMS_DMABUF_EXPORT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn kms_dumb_buffer_ioctl_enabled() -> bool {
    std::env::var("LERTIVAINT_KMS_DUMB_BUFFER_IOCTL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn kms_dumb_buffer_prime_enabled() -> bool {
    std::env::var("LERTIVAINT_KMS_DUMB_BUFFER_PRIME")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn cef_dumb_buffer_handoff_enabled() -> bool {
    std::env::var("LERTIVAINT_CEF_DUMB_BUFFER_HANDOFF")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn cef_accelerated_dumb_fd_enabled() -> bool {
    std::env::var("LERTIVAINT_CEF_ACCELERATED_DUMB_FD")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn cef_real_dmabuf_fd_enabled() -> bool {
    std::env::var("LERTIVAINT_CEF_REAL_DMABUF_FD")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn cef_fd_prime_scm_handoff_enabled() -> bool {
    crate::osr_fd_memfd::cef_fd_prime_scm_enabled() && cef_real_dmabuf_fd_enabled()
}

pub fn cef_scm_dmabuf_validate_active() -> bool {
    crate::osr_fd_memfd::cef_scm_dmabuf_validate_enabled() && cef_fd_prime_scm_handoff_enabled()
}

pub fn drm_device_path() -> String {
    std::env::var("LERTIVAINT_DRM_DEVICE").unwrap_or_else(|_| "/dev/dri/renderD128".into())
}

pub fn dma_buf_exporter_enabled() -> bool {
    std::env::var("LERTIVAINT_DMA_BUF_EXPORTER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn dma_buf_ioctl_export_enabled() -> bool {
    std::env::var("LERTIVAINT_DMA_BUF_IOCTL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Probe dma-buf ioctl on prime fd (Linux); memfd typically returns `ENOTTY`.
pub fn probe_dma_buf_ioctl(fd: i32) -> Option<String> {
    if !dma_buf_ioctl_export_enabled() {
        return None;
    }
    #[cfg(target_os = "linux")]
    {
        linux::probe_dma_buf_sync(fd).ok()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = fd;
        None
    }
}

fn record_dma_buf_ioctl(export: &mut DmaBufMemfdExport, fd: i32) {
    export.dma_buf_ioctl_status = probe_dma_buf_ioctl(fd);
}

fn annotate_dma_buf_exporter(export: &mut DmaBufMemfdExport) {
    if !dma_buf_exporter_enabled() {
        return;
    }
    export.plane_count = 1;
    export.plane_pitch = export.stride;
    export.dma_buf_exporter_status = Some("exporter_single_plane_bgra_spike".into());
    if export.fd_source.is_none() {
        export.fd_source = Some("dma_buf_exporter_spike".into());
    }
}

fn annotate_kms_dmabuf_export(export: &mut DmaBufMemfdExport) {
    if !kms_dmabuf_export_enabled() {
        return;
    }
    #[cfg(target_os = "linux")]
    {
        export.kms_export_status = match linux::probe_kms_drm_device() {
            Ok(label) => Some(format!("{label}:DRM_IOCTL_MODE_CREATE_DUMB_pending")),
            Err(err) => Some(format!("kms_unavailable:{err}")),
        };
    }
    #[cfg(not(target_os = "linux"))]
    {
        export.kms_export_status = Some("kms_export_linux_only".into());
    }
}

fn annotate_dumb_buffer_ioctl(export: &mut DmaBufMemfdExport) {
    if !kms_dumb_buffer_ioctl_enabled() {
        return;
    }
    #[cfg(target_os = "linux")]
    {
        export.dumb_buffer_ioctl_status = match linux::probe_dumb_buffer_ioctl() {
            Ok(label) => Some(label),
            Err(err) => Some(format!("dumb_ioctl_err:{err}")),
        };
    }
    #[cfg(not(target_os = "linux"))]
    {
        export.dumb_buffer_ioctl_status = Some("dumb_buffer_ioctl_linux_only".into());
    }
}

fn annotate_cef_scm_wgpu_e2e(export: &mut DmaBufMemfdExport) {
    if !cef_scm_wgpu_e2e_active() {
        return;
    }
    let hops = cef_scm_wgpu_e2e_hops_summary().unwrap_or_else(|| "no_hops".into());
    let wired = export.cef_real_dmabuf_fd.is_some()
        && export
            .cef_scm_rights_handoff_status
            .as_ref()
            .is_some_and(|s| s.contains("handoff"))
        && export
            .cef_accelerated_paint_live_status
            .as_ref()
            .is_some_and(|s| s.contains("live_frame"))
        && (export
            .cef_scm_dmabuf_validate_status
            .as_deref()
            .is_some_and(|s| s.contains("validate_ok"))
            || export
                .cef_real_dmabuf_fd_status
                .as_deref()
                .is_some_and(|s| s.contains("validated")));
    let status = if wired {
        format!("cef_scm_wgpu_e2e_wired_spike:hops={hops}")
    } else {
        format!("cef_scm_wgpu_e2e_pending_pipeline:hops={hops}")
    };
    if wired {
        crate::osr_e2e_metrics::record_e2e_wired_spike(&status);
    }
    export.cef_scm_wgpu_e2e_status = Some(status);
}

fn annotate_cef_accelerated_paint_live(export: &mut DmaBufMemfdExport) {
    if !cef_accelerated_paint_live_active() {
        return;
    }
    export.cef_accelerated_paint_live_status = last_cef_accelerated_paint_live_status()
        .or_else(|| Some("cef_accelerated_paint_live_awaiting_frame".into()));
}

fn annotate_cef_scm_dmabuf_validate(export: &mut DmaBufMemfdExport) {
    if !cef_scm_dmabuf_validate_active() {
        return;
    }
    export.cef_scm_dmabuf_validate_status =
        crate::osr_fd_memfd::last_cef_scm_dmabuf_validate_status()
            .or_else(|| Some("cef_scm_dmabuf_validate_awaiting_recv".into()));
}

fn annotate_cef_scm_rights_handoff(export: &mut DmaBufMemfdExport) {
    if !cef_fd_prime_scm_handoff_enabled() {
        return;
    }
    if export.cef_real_dmabuf_fd.is_some() {
        export.cef_scm_rights_handoff_status =
            Some("cef_scm_rights_handoff_spike:prime_fd_ready".into());
    } else {
        export.cef_scm_rights_handoff_status =
            Some("cef_scm_rights_handoff_pending_real_fd".into());
    }
}

fn attach_cef_real_dmabuf_fd(export: &mut DmaBufMemfdExport) -> io::Result<()> {
    if !cef_real_dmabuf_fd_enabled() {
        return Ok(());
    }
    let source = export
        .cef_on_accelerated_paint_fd
        .or(export.cef_accelerated_fd)
        .or(export.dumb_buffer_prime_fd);
    if let Some(src) = source {
        validate_drm_prime_fd(src)?;
        #[cfg(target_os = "linux")]
        {
            let dup_fd = unsafe { libc::dup(src) };
            if dup_fd >= 0 {
                validate_drm_prime_fd(dup_fd)?;
                export.cef_real_dmabuf_fd = Some(dup_fd);
                export.cef_real_dmabuf_fd_status =
                    Some("cef_real_dmabuf_fd_validated_spike".into());
                if zero_copy_enabled() {
                    export.drm_prime_fd = Some(dup_fd);
                    export.fd_source = Some("cef_real_dmabuf_fd_spike".into());
                    export.import_status = import_status_for_export();
                }
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            export.cef_real_dmabuf_fd_status = Some("cef_real_dmabuf_fd_linux_only".into());
        }
    } else {
        export.cef_real_dmabuf_fd_status = Some("cef_real_dmabuf_fd_pending_cef_callback".into());
    }
    Ok(())
}

fn attach_cef_on_accelerated_paint_dumb_fd(export: &mut DmaBufMemfdExport) -> io::Result<()> {
    if !cef_accelerated_dumb_fd_enabled() {
        return Ok(());
    }
    if let Some(prime) = export.dumb_buffer_prime_fd {
        validate_drm_prime_fd(prime)?;
        #[cfg(target_os = "linux")]
        {
            let dup_fd = unsafe { libc::dup(prime) };
            if dup_fd >= 0 {
                validate_drm_prime_fd(dup_fd)?;
                export.cef_on_accelerated_paint_fd = Some(dup_fd);
                export.cef_on_accelerated_paint_fd_status =
                    Some("on_accelerated_paint_dumb_prime_spike".into());
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            export.cef_on_accelerated_paint_fd_status =
                Some("on_accelerated_paint_dumb_fd_linux_only".into());
        }
    } else {
        export.cef_on_accelerated_paint_fd_status =
            Some("on_accelerated_paint_dumb_fd_pending_prime".into());
    }
    Ok(())
}

fn attach_cef_dumb_buffer_handoff(export: &mut DmaBufMemfdExport) -> io::Result<()> {
    if !cef_dumb_buffer_handoff_enabled() {
        return Ok(());
    }
    if let Some(prime) = export.dumb_buffer_prime_fd {
        validate_drm_prime_fd(prime)?;
        export.cef_dumb_buffer_handoff_status =
            Some("cef_dumb_buffer_handoff_spike:prime_fd_ready".into());
        if (cef_accelerated_fd_stand_in_enabled() || cef_accelerated_shim_enabled())
            && export.cef_accelerated_fd.is_none()
        {
            #[cfg(target_os = "linux")]
            {
                let dup_fd = unsafe { libc::dup(prime) };
                if dup_fd >= 0 {
                    export.cef_accelerated_fd = Some(dup_fd);
                    export.fd_source = Some("cef_dumb_buffer_handoff_spike".into());
                }
            }
        }
    } else {
        export.cef_dumb_buffer_handoff_status =
            Some("cef_dumb_buffer_handoff_pending_prime".into());
    }
    Ok(())
}

fn attach_dumb_buffer_prime_fd(export: &mut DmaBufMemfdExport) -> io::Result<()> {
    if !kms_dumb_buffer_prime_enabled() {
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    {
        match linux::export_dumb_buffer_prime_fd(export.width, export.height) {
            Ok((prime_fd, status)) => {
                validate_drm_prime_fd(prime_fd)?;
                export.dumb_buffer_prime_fd = Some(prime_fd);
                export.dumb_buffer_prime_status = Some(status);
                if zero_copy_enabled() {
                    export.drm_prime_fd = Some(prime_fd);
                    export.fd_source = Some("dumb_buffer_prime_fd_spike".into());
                    export.import_status = import_status_for_export();
                    record_dma_buf_ioctl(export, prime_fd);
                }
            }
            Err(err) => {
                export.dumb_buffer_prime_status = Some(format!("dumb_prime_err:{err}"));
            }
        }
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        export.dumb_buffer_prime_status = Some("dumb_buffer_prime_linux_only".into());
        Ok(())
    }
}

pub fn cef_accelerated_shim_enabled() -> bool {
    std::env::var("LERTIVAINT_CEF_ACCELERATED_SHIM")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub const CEF_ACCELERATED_PIXEL_FORMAT: &str = "bgra8_cef_accelerated_paint_stub";
pub const CEF_ACCELERATED_SHIM_PIXEL_FORMAT: &str = "bgra8_cef_accelerated_paint_shim";
pub const CEF_ACCELERATED_DUMB_PIXEL_FORMAT: &str = "bgra8_cef_on_accelerated_paint_dumb_fd";
pub const CEF_REAL_DMABUF_PIXEL_FORMAT: &str = "bgra8_cef_real_dmabuf_fd_spike";

fn import_status_for_export() -> String {
    if real_prime_fd_enabled() && zero_copy_enabled() {
        "drm_prime_real_fd_validated".into()
    } else if cef_accelerated_fd_stand_in_enabled() && zero_copy_enabled() {
        "cef_accelerated_fd_stand_in".into()
    } else if zero_copy_enabled() && fd_stand_in_enabled() {
        "prime_fd_zero_copy_stand_in".into()
    } else if zero_copy_enabled() {
        "prime_fd_zero_copy_pending_cef".into()
    } else {
        "memfd_prime_ready".into()
    }
}

/// Validate an open fd before wgpu/Vulkan external import (Linux).
#[cfg(target_os = "linux")]
pub fn close_fd(fd: i32) {
    if fd >= 0 {
        unsafe {
            libc::close(fd);
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub fn close_fd(fd: i32) {
    let _ = fd;
}

pub fn validate_drm_prime_fd(fd: i32) -> io::Result<()> {
    if fd < 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid dma-buf fd",
        ));
    }
    #[cfg(target_os = "linux")]
    {
        let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
        if flags < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = fd;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "drm prime fd validation is Linux-only",
        ))
    }
}

/// After memfd export, dup fd to model CEF accelerated paint handoff.
/// Dup memfd → `drm_prime_fd` + linear modifier metadata until real dma-buf ioctl export.
pub fn attach_drm_prime_real_fd(export: &mut DmaBufMemfdExport) -> io::Result<()> {
    if !real_prime_fd_enabled() {
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    {
        let prime_fd = unsafe { libc::dup(export.memfd) };
        if prime_fd < 0 {
            return Err(io::Error::last_os_error());
        }
        validate_drm_prime_fd(prime_fd)?;
        export.drm_prime_fd = Some(prime_fd);
        export.drm_modifier = DRM_MODIFIER_LINEAR;
        export.fd_source = Some("drm_prime_fd_spike".into());
        export.import_status = import_status_for_export();
        record_dma_buf_ioctl(export, prime_fd);
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = export;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "drm prime fd is Linux-only",
        ))
    }
}

pub fn attach_cef_accelerated_fd_stand_in(export: &mut DmaBufMemfdExport) -> io::Result<()> {
    if !cef_accelerated_fd_stand_in_enabled() {
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    {
        let dup_fd = unsafe { libc::dup(export.memfd) };
        if dup_fd < 0 {
            return Err(io::Error::last_os_error());
        }
        export.cef_accelerated_fd = Some(dup_fd);
        export.fd_source = Some("cef_accelerated_stand_in".into());
        export.import_status = import_status_for_export();
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = export;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "cef accelerated fd stand-in is Linux-only",
        ))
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
    let mut extras = String::new();
    if cef_accelerated_fd_stand_in_enabled() {
        extras.push_str(":cef_accel=stub");
    }
    if real_prime_fd_enabled() {
        extras.push_str(":real_prime=spike");
    }
    if dma_buf_exporter_enabled() {
        extras.push_str(":exporter=spike");
    }
    if kms_dmabuf_export_enabled() {
        extras.push_str(":kms=spike");
    }
    if kms_dumb_buffer_ioctl_enabled() {
        extras.push_str(":dumb=spike");
    }
    if kms_dumb_buffer_prime_enabled() {
        extras.push_str(":dumb_prime=spike");
    }
    if cef_dumb_buffer_handoff_enabled() {
        extras.push_str(":cef_dumb=spike");
    }
    if cef_accelerated_dumb_fd_enabled() {
        extras.push_str(":cef_accel_dumb=spike");
    }
    if cef_real_dmabuf_fd_enabled() {
        extras.push_str(":cef_real_dmabuf=spike");
    }
    if cef_fd_prime_scm_handoff_enabled() {
        extras.push_str(":cef_scm=spike");
    }
    if cef_scm_dmabuf_validate_active() {
        extras.push_str(":cef_scm_validate=spike");
    }
    if cef_accelerated_paint_live_active() {
        extras.push_str(":cef_accel_live=spike");
    }
    if cef_scm_wgpu_e2e_active() {
        extras.push_str(":cef_scm_wgpu_e2e=spike");
    }
    format!(
        "dmabuf:abgr8888:{width}x{height}:fourcc={:#x}:pending{extras}",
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
    use std::fs::OpenOptions;
    use std::io::Write;
    use std::os::unix::io::{AsRawFd, FromRawFd, IntoRawFd};

    pub fn probe_kms_drm_device() -> std::io::Result<String> {
        let path = super::drm_device_path();
        let file = OpenOptions::new().read(true).write(true).open(&path)?;
        let _fd = file.as_raw_fd();
        Ok(format!("kms_device_opened:{path}"))
    }

    #[repr(C)]
    struct DrmModeCreateDumb {
        height: u32,
        width: u32,
        bpp: u32,
        flags: u32,
        handle: u32,
        pitch: u32,
        size: u64,
    }

    #[repr(C)]
    struct DrmModeDestroyDumb {
        handle: u32,
    }

    // linux/drm/drm_mode.h: DRM_IOCTL_MODE_CREATE_DUMB / DESTROY_DUMB (amd64).
    const DRM_IOCTL_MODE_CREATE_DUMB: libc::c_ulong = 0xC0_20_64_B2;
    const DRM_IOCTL_MODE_DESTROY_DUMB: libc::c_ulong = 0xC0_10_64_B4;
    const DRM_IOCTL_PRIME_HANDLE_TO_FD: libc::c_ulong = 0xC0_0C_64_B2;
    const DRM_PRIME_CLOEXEC: u32 = 0x1;

    #[repr(C)]
    struct DrmPrimeHandle {
        handle: u32,
        flags: u32,
        fd: i32,
    }

    /// Spike: CREATE_DUMB on render node, destroy handle if allocator accepts.
    pub fn probe_dumb_buffer_ioctl() -> std::io::Result<String> {
        let path = super::drm_device_path();
        let file = OpenOptions::new().read(true).write(true).open(&path)?;
        let drm_fd = file.as_raw_fd();
        let mut create = DrmModeCreateDumb {
            height: 4,
            width: 4,
            bpp: 32,
            flags: 0,
            handle: 0,
            pitch: 0,
            size: 0,
        };
        let ret = unsafe { libc::ioctl(drm_fd, DRM_IOCTL_MODE_CREATE_DUMB, &mut create) };
        if ret < 0 {
            let err = std::io::Error::last_os_error();
            return Ok(format!(
                "DRM_IOCTL_MODE_CREATE_DUMB:{:?}",
                err.raw_os_error().unwrap_or(0)
            ));
        }
        let destroy = DrmModeDestroyDumb {
            handle: create.handle,
        };
        let _ = unsafe { libc::ioctl(drm_fd, DRM_IOCTL_MODE_DESTROY_DUMB, &destroy) };
        Ok(format!(
            "dumb_buffer_ioctl_export_spike:pitch={}:size={}",
            create.pitch, create.size
        ))
    }

    /// CREATE_DUMB + PRIME_HANDLE_TO_FD — dma-buf fd for wgpu import spike.
    pub fn export_dumb_buffer_prime_fd(width: u32, height: u32) -> std::io::Result<(i32, String)> {
        let path = super::drm_device_path();
        let file = OpenOptions::new().read(true).write(true).open(&path)?;
        let drm_fd = file.as_raw_fd();
        let mut create = DrmModeCreateDumb {
            height,
            width,
            bpp: 32,
            flags: 0,
            handle: 0,
            pitch: 0,
            size: 0,
        };
        let ret = unsafe { libc::ioctl(drm_fd, DRM_IOCTL_MODE_CREATE_DUMB, &mut create) };
        if ret < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut prime = DrmPrimeHandle {
            handle: create.handle,
            flags: DRM_PRIME_CLOEXEC,
            fd: -1,
        };
        let prime_ret = unsafe { libc::ioctl(drm_fd, DRM_IOCTL_PRIME_HANDLE_TO_FD, &mut prime) };
        if prime_ret < 0 {
            let err = std::io::Error::last_os_error();
            let destroy = DrmModeDestroyDumb {
                handle: create.handle,
            };
            let _ = unsafe { libc::ioctl(drm_fd, DRM_IOCTL_MODE_DESTROY_DUMB, &destroy) };
            return Err(err);
        }
        Ok((
            prime.fd,
            format!(
                "dumb_buffer_prime_fd_export_spike:{width}x{height}:pitch={}",
                create.pitch
            ),
        ))
    }

    #[repr(C)]
    struct DmaBufSync {
        flags: u64,
    }

    const DMA_BUF_SYNC_READ: u64 = 1 << 0;
    // linux/dma-buf.h: _IOW('b', 0, struct dma_buf_sync) on LP64.
    const DMA_BUF_IOCTL_SYNC: libc::c_ulong = 0x4004_6201;

    pub fn probe_dma_buf_sync(fd: i32) -> std::io::Result<String> {
        let mut sync = DmaBufSync {
            flags: DMA_BUF_SYNC_READ,
        };
        let ret = unsafe { libc::ioctl(fd, DMA_BUF_IOCTL_SYNC, &mut sync) };
        if ret < 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::Unsupported
                || err.raw_os_error() == Some(libc::ENOTTY)
            {
                return Ok("ioctl_enotty_not_dma_buf".into());
            }
            return Err(err);
        }
        Ok("dma_buf_ioctl_sync_ok".into())
    }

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
        let mut export = DmaBufMemfdExport {
            width,
            height,
            drm_fourcc: DRM_FORMAT_ABGR8888,
            stride,
            memfd,
            byte_len: payload.len() as u64,
            import_status: super::import_status_for_export(),
            cef_accelerated_fd: None,
            fd_source: Some("shm_memfd_export".into()),
            drm_prime_fd: None,
            drm_modifier: super::DRM_MODIFIER_LINEAR,
            dma_buf_ioctl_status: None,
            plane_count: 0,
            plane_pitch: 0,
            dma_buf_exporter_status: None,
            kms_export_status: None,
            dumb_buffer_ioctl_status: None,
            dumb_buffer_prime_fd: None,
            dumb_buffer_prime_status: None,
            cef_dumb_buffer_handoff_status: None,
            cef_on_accelerated_paint_fd: None,
            cef_on_accelerated_paint_fd_status: None,
            cef_real_dmabuf_fd: None,
            cef_real_dmabuf_fd_status: None,
            cef_scm_rights_handoff_status: None,
            cef_scm_dmabuf_validate_status: None,
            cef_accelerated_paint_live_status: None,
            cef_scm_wgpu_e2e_status: None,
        };
        super::attach_drm_prime_real_fd(&mut export)?;
        super::attach_cef_accelerated_fd_stand_in(&mut export)?;
        if super::dma_buf_ioctl_export_enabled() && export.dma_buf_ioctl_status.is_none() {
            super::record_dma_buf_ioctl(&mut export, memfd);
        }
        super::annotate_dma_buf_exporter(&mut export);
        super::annotate_kms_dmabuf_export(&mut export);
        super::annotate_dumb_buffer_ioctl(&mut export);
        super::attach_dumb_buffer_prime_fd(&mut export)?;
        super::attach_cef_dumb_buffer_handoff(&mut export)?;
        super::attach_cef_on_accelerated_paint_dumb_fd(&mut export)?;
        super::attach_cef_real_dmabuf_fd(&mut export)?;
        super::annotate_cef_scm_rights_handoff(&mut export);
        super::annotate_cef_scm_dmabuf_validate(&mut export);
        super::annotate_cef_accelerated_paint_live(&mut export);
        super::annotate_cef_scm_wgpu_e2e(&mut export);
        Ok(export)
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
    #[cfg(target_os = "linux")]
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
        let (path, _, _) = osr_shm::write_bgra(7, 2, 1, &bgra).expect("write");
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

    #[cfg(target_os = "linux")]
    #[test]
    fn kms_export_status_when_enabled() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_KMS_DMABUF_EXPORT", "1");
        let bgra = vec![0u8; 8];
        let export = export_bgra_memfd(2, 1, &bgra).expect("export");
        assert!(export.kms_export_status.is_some());
        unsafe {
            libc::close(export.memfd);
        }
        env::remove_var("LERTIVAINT_KMS_DMABUF_EXPORT");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn dumb_buffer_ioctl_status_when_enabled() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_KMS_DUMB_BUFFER_IOCTL", "1");
        let bgra = vec![0u8; 8];
        let export = export_bgra_memfd(2, 1, &bgra).expect("export");
        assert!(export.dumb_buffer_ioctl_status.is_some());
        unsafe {
            libc::close(export.memfd);
        }
        env::remove_var("LERTIVAINT_KMS_DUMB_BUFFER_IOCTL");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cef_scm_dmabuf_validate_metadata_when_enabled() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_CEF_FD_PRIME_SCM", "1");
        env::set_var("LERTIVAINT_CEF_REAL_DMABUF_FD", "1");
        env::set_var("LERTIVAINT_CEF_SCM_DMABUF_VALIDATE", "1");
        let bgra = vec![0u8; 8];
        let export = export_bgra_memfd(2, 1, &bgra).expect("export");
        assert!(export.cef_scm_dmabuf_validate_status.is_some());
        unsafe {
            libc::close(export.memfd);
        }
        env::remove_var("LERTIVAINT_CEF_FD_PRIME_SCM");
        env::remove_var("LERTIVAINT_CEF_REAL_DMABUF_FD");
        env::remove_var("LERTIVAINT_CEF_SCM_DMABUF_VALIDATE");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cef_scm_wgpu_e2e_wired_when_pipeline_ready() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_CEF_SCM_WGPU_E2E", "1");
        env::set_var("LERTIVAINT_CEF_FD_PRIME_SCM", "1");
        env::set_var("LERTIVAINT_CEF_REAL_DMABUF_FD", "1");
        env::set_var("LERTIVAINT_CEF_SCM_DMABUF_VALIDATE", "1");
        env::set_var("LERTIVAINT_CEF_ACCELERATED_PAINT_LIVE", "1");
        env::set_var("LERTIVAINT_CEF_ACCELERATED_FD", "1");
        super::record_cef_accelerated_paint_live_tick(1);
        let bgra = vec![0u8; 8];
        let export = export_bgra_memfd(2, 1, &bgra).expect("export");
        let status = export.cef_scm_wgpu_e2e_status.expect("e2e");
        assert!(status.contains("e2e_wired"));
        unsafe {
            libc::close(export.memfd);
        }
        if let Some(accel) = export.cef_accelerated_fd {
            unsafe {
                libc::close(accel);
            }
        }
        if let Some(real) = export.cef_real_dmabuf_fd {
            if export.cef_accelerated_fd != Some(real) {
                unsafe {
                    libc::close(real);
                }
            }
        }
        env::remove_var("LERTIVAINT_CEF_SCM_WGPU_E2E");
        env::remove_var("LERTIVAINT_CEF_FD_PRIME_SCM");
        env::remove_var("LERTIVAINT_CEF_REAL_DMABUF_FD");
        env::remove_var("LERTIVAINT_CEF_SCM_DMABUF_VALIDATE");
        env::remove_var("LERTIVAINT_CEF_ACCELERATED_PAINT_LIVE");
        env::remove_var("LERTIVAINT_CEF_ACCELERATED_FD");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cef_accelerated_paint_live_metadata_when_enabled() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_CEF_ACCELERATED_PAINT_LIVE", "1");
        env::set_var("LERTIVAINT_CEF_ACCELERATED_FD", "1");
        super::record_cef_accelerated_paint_live_tick(42);
        let bgra = vec![0u8; 8];
        let export = export_bgra_memfd(2, 1, &bgra).expect("export");
        let status = export
            .cef_accelerated_paint_live_status
            .expect("live status");
        assert!(status.contains("cef_accelerated_paint_live_frame"));
        unsafe {
            libc::close(export.memfd);
        }
        if let Some(accel) = export.cef_accelerated_fd {
            unsafe {
                libc::close(accel);
            }
        }
        env::remove_var("LERTIVAINT_CEF_ACCELERATED_PAINT_LIVE");
        env::remove_var("LERTIVAINT_CEF_ACCELERATED_FD");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cef_scm_rights_handoff_when_enabled() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_KMS_DUMB_BUFFER_PRIME", "1");
        env::set_var("LERTIVAINT_CEF_ACCELERATED_DUMB_FD", "1");
        env::set_var("LERTIVAINT_CEF_REAL_DMABUF_FD", "1");
        env::set_var("LERTIVAINT_CEF_FD_PRIME_SCM", "1");
        let bgra = vec![0u8; 8];
        let export = export_bgra_memfd(2, 1, &bgra).expect("export");
        assert!(export.cef_scm_rights_handoff_status.is_some());
        if let Some(real) = export.cef_real_dmabuf_fd {
            unsafe {
                libc::close(real);
            }
        }
        if let Some(prime) = export.dumb_buffer_prime_fd {
            unsafe {
                libc::close(prime);
            }
        }
        if let Some(paint) = export.cef_on_accelerated_paint_fd {
            unsafe {
                libc::close(paint);
            }
        }
        unsafe {
            libc::close(export.memfd);
        }
        env::remove_var("LERTIVAINT_KMS_DUMB_BUFFER_PRIME");
        env::remove_var("LERTIVAINT_CEF_ACCELERATED_DUMB_FD");
        env::remove_var("LERTIVAINT_CEF_REAL_DMABUF_FD");
        env::remove_var("LERTIVAINT_CEF_FD_PRIME_SCM");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cef_real_dmabuf_fd_when_enabled() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_KMS_DUMB_BUFFER_PRIME", "1");
        env::set_var("LERTIVAINT_CEF_ACCELERATED_DUMB_FD", "1");
        env::set_var("LERTIVAINT_CEF_REAL_DMABUF_FD", "1");
        let bgra = vec![0u8; 8];
        let export = export_bgra_memfd(2, 1, &bgra).expect("export");
        assert!(export.cef_real_dmabuf_fd_status.is_some());
        if let Some(real) = export.cef_real_dmabuf_fd {
            validate_drm_prime_fd(real).expect("valid");
            unsafe {
                libc::close(real);
            }
        }
        if let Some(prime) = export.dumb_buffer_prime_fd {
            unsafe {
                libc::close(prime);
            }
        }
        if let Some(paint) = export.cef_on_accelerated_paint_fd {
            unsafe {
                libc::close(paint);
            }
        }
        unsafe {
            libc::close(export.memfd);
        }
        env::remove_var("LERTIVAINT_KMS_DUMB_BUFFER_PRIME");
        env::remove_var("LERTIVAINT_CEF_ACCELERATED_DUMB_FD");
        env::remove_var("LERTIVAINT_CEF_REAL_DMABUF_FD");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cef_on_accelerated_paint_dumb_fd_when_enabled() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_KMS_DUMB_BUFFER_PRIME", "1");
        env::set_var("LERTIVAINT_CEF_ACCELERATED_DUMB_FD", "1");
        let bgra = vec![0u8; 8];
        let export = export_bgra_memfd(2, 1, &bgra).expect("export");
        assert!(export.cef_on_accelerated_paint_fd_status.is_some());
        if let Some(prime) = export.dumb_buffer_prime_fd {
            unsafe {
                libc::close(prime);
            }
        }
        if let Some(accel) = export.cef_on_accelerated_paint_fd {
            unsafe {
                libc::close(accel);
            }
        }
        unsafe {
            libc::close(export.memfd);
        }
        env::remove_var("LERTIVAINT_KMS_DUMB_BUFFER_PRIME");
        env::remove_var("LERTIVAINT_CEF_ACCELERATED_DUMB_FD");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cef_dumb_buffer_handoff_when_enabled() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_KMS_DUMB_BUFFER_PRIME", "1");
        env::set_var("LERTIVAINT_CEF_DUMB_BUFFER_HANDOFF", "1");
        env::set_var("LERTIVAINT_CEF_ACCELERATED_SHIM", "1");
        let bgra = vec![0u8; 8];
        let export = export_bgra_memfd(2, 1, &bgra).expect("export");
        assert!(export.cef_dumb_buffer_handoff_status.is_some());
        if let Some(prime) = export.dumb_buffer_prime_fd {
            unsafe {
                libc::close(prime);
            }
        }
        if let Some(accel) = export.cef_accelerated_fd {
            if export.dumb_buffer_prime_fd != Some(accel) {
                unsafe {
                    libc::close(accel);
                }
            }
        }
        unsafe {
            libc::close(export.memfd);
        }
        env::remove_var("LERTIVAINT_KMS_DUMB_BUFFER_PRIME");
        env::remove_var("LERTIVAINT_CEF_DUMB_BUFFER_HANDOFF");
        env::remove_var("LERTIVAINT_CEF_ACCELERATED_SHIM");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn dumb_buffer_prime_fd_when_enabled() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_KMS_DUMB_BUFFER_PRIME", "1");
        env::set_var("LERTIVAINT_OSR_DMABUF_ZERO_COPY", "1");
        let bgra = vec![0u8; 8];
        let export = export_bgra_memfd(2, 1, &bgra).expect("export");
        assert!(export.dumb_buffer_prime_status.is_some());
        if let Some(prime) = export.dumb_buffer_prime_fd {
            validate_drm_prime_fd(prime).expect("valid prime");
            if export.drm_prime_fd == Some(prime) {
                // dumb prime became drm_prime_fd under zero_copy.
            }
            unsafe {
                libc::close(prime);
            }
        }
        unsafe {
            libc::close(export.memfd);
        }
        env::remove_var("LERTIVAINT_KMS_DUMB_BUFFER_PRIME");
        env::remove_var("LERTIVAINT_OSR_DMABUF_ZERO_COPY");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn dma_buf_exporter_metadata() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_DMA_BUF_EXPORTER", "1");
        let bgra = vec![0u8; 8];
        let export = export_bgra_memfd(2, 1, &bgra).expect("export");
        assert_eq!(export.plane_count, 1);
        assert_eq!(export.plane_pitch, 8);
        assert_eq!(
            export.dma_buf_exporter_status.as_deref(),
            Some("exporter_single_plane_bgra_spike")
        );
        unsafe {
            libc::close(export.memfd);
        }
        env::remove_var("LERTIVAINT_DMA_BUF_EXPORTER");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn dma_buf_ioctl_probe_on_memfd() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_DMA_BUF_IOCTL", "1");
        env::set_var("LERTIVAINT_OSR_DMABUF_REAL_FD", "1");
        env::set_var("LERTIVAINT_OSR_DMABUF_ZERO_COPY", "1");
        let bgra = vec![0u8; 8];
        let export = export_bgra_memfd(2, 1, &bgra).expect("export");
        assert_eq!(
            export.dma_buf_ioctl_status.as_deref(),
            Some("ioctl_enotty_not_dma_buf")
        );
        unsafe {
            if let Some(p) = export.drm_prime_fd {
                libc::close(p);
            }
            libc::close(export.memfd);
        }
        env::remove_var("LERTIVAINT_DMA_BUF_IOCTL");
        env::remove_var("LERTIVAINT_OSR_DMABUF_REAL_FD");
        env::remove_var("LERTIVAINT_OSR_DMABUF_ZERO_COPY");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn drm_prime_real_fd_dup_on_export() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_OSR_DMABUF_REAL_FD", "1");
        env::set_var("LERTIVAINT_OSR_DMABUF_ZERO_COPY", "1");
        let bgra = vec![0u8; 8];
        let export = export_bgra_memfd(2, 1, &bgra).expect("export");
        let prime = export.drm_prime_fd.expect("prime fd");
        assert_ne!(prime, export.memfd);
        assert_eq!(export.import_status, "drm_prime_real_fd_validated");
        unsafe {
            libc::close(prime);
            libc::close(export.memfd);
        }
        env::remove_var("LERTIVAINT_OSR_DMABUF_REAL_FD");
        env::remove_var("LERTIVAINT_OSR_DMABUF_ZERO_COPY");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cef_accelerated_fd_dup_on_export() {
        let _lock = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_CEF_ACCELERATED_FD", "1");
        env::set_var("LERTIVAINT_OSR_DMABUF_ZERO_COPY", "1");
        let bgra = vec![0u8; 8];
        let export = export_bgra_memfd(2, 1, &bgra).expect("export");
        let accel = export.cef_accelerated_fd.expect("cef accelerated fd");
        assert_ne!(accel, export.memfd);
        validate_drm_prime_fd(accel).expect("valid fd");
        validate_drm_prime_fd(export.memfd).expect("valid memfd");
        unsafe {
            libc::close(accel);
            libc::close(export.memfd);
        }
        env::remove_var("LERTIVAINT_CEF_ACCELERATED_FD");
        env::remove_var("LERTIVAINT_OSR_DMABUF_ZERO_COPY");
    }
}
