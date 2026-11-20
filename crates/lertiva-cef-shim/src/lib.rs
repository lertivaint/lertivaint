//! dlopen `liblertiva_cef_osr` (built via `scripts/build-cef-osr-shim.mjs` when CEF is installed).

mod ffi;

use std::ffi::{c_char, c_int, c_void, CStr};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
#[cfg(target_os = "macos")]
use std::{thread, time::Duration};

pub use ffi::LertivaCefStatus;

/// OSR navigate/repaint capture: width, height, BGRA, optional accel fd, optional title.
pub type OsrPaintCapture = (u32, u32, Vec<u8>, Option<i32>, Option<String>);

type OnPaintCCallback = unsafe extern "C" fn(*mut c_void, *const u8, i32, i32);
type OnAccelCCallback = unsafe extern "C" fn(*mut c_void, i32, i32, i32, u32);
type ShimPaintInvokeResult = Result<ffi::LertivaCefStatus, CefShimError>;

static INIT: AtomicBool = AtomicBool::new(false);
static LIB: OnceLock<Result<ffi::CefOsrLib, CefShimError>> = OnceLock::new();
/// CEF on macOS is not re-entrant across threads (navigate thread vs background pump).
static CEF_LOOP_GUARD: OnceLock<Mutex<()>> = OnceLock::new();

fn cef_loop_guard() -> &'static Mutex<()> {
    CEF_LOOP_GUARD.get_or_init(|| Mutex::new(()))
}

fn with_cef_message_loop<R>(f: impl FnOnce() -> R) -> R {
    let guard = cef_loop_guard()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let _hold = guard;
    f()
}
#[cfg(target_os = "macos")]
static MAC_PUMP_STARTED: AtomicBool = AtomicBool::new(false);
#[cfg(target_os = "macos")]
static MAC_PUMP_RUNNING: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, thiserror::Error)]
pub enum CefShimError {
    #[error("CEF OSR shim not found ({0})")]
    MissingShim(String),
    #[error("CEF shim: {0}")]
    ShimFailed(String),
}

/// Platform default artifact name under `target/cef-shim/build/`.
pub fn default_shim_library_filename() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "liblertiva_cef_osr.dylib"
    }
    #[cfg(target_os = "windows")]
    {
        "lertiva_cef_osr.dll"
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        "liblertiva_cef_osr.so"
    }
}

/// Path to `liblertiva_cef_osr` (`.so` / `.dylib` / `.dll`).
pub fn shim_path_from_env() -> PathBuf {
    std::env::var("LERTIVAINT_CEF_SHIM_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from("target/cef-shim/build").join(default_shim_library_filename())
        })
}

/// CEF `browser_subprocess_path` helper built by `scripts/build-cef-osr-shim.mjs`.
pub fn subprocess_helper_path_from_env() -> PathBuf {
    std::env::var("LERTIVAINT_CEF_SUBPROCESS_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("target/cef-shim/build/cef_subprocess_helper"))
}

fn process_argv() -> Vec<std::ffi::CString> {
    std::env::args()
        .filter_map(|a| std::ffi::CString::new(a).ok())
        .collect()
}

#[cfg(target_os = "macos")]
fn macos_embedded_cef_bundle() -> bool {
    std::env::var("LERTIVAINT_CEF_EMBEDDED_IN_APP")
        .map(|v| !v.is_empty() && v != "0")
        .unwrap_or_else(|_| std::env::var("LERTIVAINT_MACOS_CEF_STAGE_DIR").is_ok())
}

/// Browser `cef_initialize` must not inherit subprocess-style argv (`--type=`).
fn browser_init_argv() -> Vec<std::ffi::CString> {
    #[cfg(target_os = "macos")]
    {
        if let Ok(exec) = std::env::var("LERTIVAINT_RENDERER_BIN") {
            if exec.contains(".app/Contents/MacOS/") {
                if let Ok(c) = std::ffi::CString::new(exec) {
                    return browser_init_argv_mac(vec![c]);
                }
            }
        }
    }
    let first: Vec<std::ffi::CString> = process_argv().into_iter().next().into_iter().collect();
    #[cfg(target_os = "macos")]
    {
        return browser_init_argv_mac(first);
    }
    #[cfg(not(target_os = "macos"))]
    {
        first
    }
}

#[cfg(target_os = "macos")]
fn browser_init_argv_mac(mut out: Vec<std::ffi::CString>) -> Vec<std::ffi::CString> {
    // Path switches belong in cef_settings_t; GPU off keeps Big Sur helpers stable after init.
    let gpu_on = std::env::var("LERTIVAINT_CEF_ENABLE_GPU")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    if !gpu_on {
        for switch in [
            "--disable-gpu",
            "--disable-gpu-compositing",
            // Fewer GPU subprocesses → less MachPortRendezvous churn on Big Sur bundles.
            "--in-process-gpu",
        ] {
            if let Ok(c) = std::ffi::CString::new(switch) {
                out.push(c);
            }
        }
    }
    out
}

#[cfg(target_os = "macos")]
fn start_macos_embedded_message_pump() {
    if !macos_embedded_cef_bundle() {
        return;
    }
    if MAC_PUMP_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    MAC_PUMP_RUNNING.store(true, Ordering::SeqCst);
    thread::Builder::new()
        .name("cef-mac-pump".into())
        .spawn(|| {
            while MAC_PUMP_RUNNING.load(Ordering::SeqCst) {
                if INIT.load(Ordering::Acquire) {
                    let _ = with_cef_message_loop(|| {
                        if let Ok(l) = lib() {
                            l.do_message_loop_work();
                        }
                    });
                }
                thread::sleep(Duration::from_millis(10));
            }
        })
        .ok();
}

fn wants_cef_embed_backend() -> bool {
    std::env::var("LERTIVAINT_PAINT_BACKEND")
        .map(|v| v.eq_ignore_ascii_case("cef-embed"))
        .unwrap_or(false)
}

/// True when this executable is `cef_subprocess_helper` (not `explorer-renderer`).
fn running_as_subprocess_helper(argv: &[std::ffi::CString]) -> bool {
    let helper = subprocess_helper_path_from_env();
    let Some(argv0) = argv.first() else {
        return false;
    };
    let argv0 = std::path::PathBuf::from(argv0.to_string_lossy().as_ref());
    if let (Ok(a), Ok(h)) = (argv0.canonicalize(), helper.canonicalize()) {
        return a == h;
    }
    helper.file_name() == argv0.file_name()
}

fn lib() -> Result<&'static ffi::CefOsrLib, CefShimError> {
    match LIB.get_or_init(|| ffi::CefOsrLib::load(&shim_path_from_env())) {
        Ok(lib) => Ok(lib),
        Err(err) => Err(err.clone()),
    }
}

/// Call at browser start when `LERTIVAINT_PAINT_BACKEND=cef-embed`.
/// Only `cef_subprocess_helper` may exit; `explorer-renderer` must reach IPC even when
/// `cef_execute_process` mis-returns a subprocess code on bundled Big Sur layouts.
pub fn cef_subprocess_early_exit_if_needed() -> Result<(), CefShimError> {
    if !wants_cef_embed_backend() {
        return Ok(());
    }
    let argv = process_argv();
    if !running_as_subprocess_helper(&argv) {
        // Browser (`explorer-renderer-bin`): subprocess helper is a separate Mach-O.
        // Skipping early `cef_execute_process` avoids CEF abort before stdio IPC on bundled macOS.
        return Ok(());
    }
    let path = shim_path_from_env();
    if !path.is_file() {
        return Ok(());
    }
    let lib = match ffi::CefOsrLib::load(&path) {
        Ok(lib) => lib,
        Err(err) => {
            eprintln!("cef subprocess helper: cef shim load skipped: {err}");
            return Ok(());
        }
    };
    if let Some(code) = lib.try_execute_subprocess(&argv) {
        std::process::exit(code);
    }
    Ok(())
}

/// Initialize CEF via native shim (idempotent).
pub fn init(cef_root: &str) -> Result<(), CefShimError> {
    if INIT.load(Ordering::Acquire) {
        return Ok(());
    }
    let l = lib()?;
    let argv = browser_init_argv();
    let sub = subprocess_helper_path_from_env();
    let sub = sub.to_str().filter(|s| !s.is_empty());
    let status = with_cef_message_loop(|| l.init2(cef_root, sub, &argv));
    if status.ok == 0 {
        let msg = cstr_lossy(&status.message);
        return Err(CefShimError::ShimFailed(msg));
    }
    INIT.store(true, Ordering::Release);
    #[cfg(target_os = "macos")]
    start_macos_embedded_message_pump();
    Ok(())
}

pub fn cef_accelerated_shim_enabled() -> bool {
    std::env::var("LERTIVAINT_CEF_ACCELERATED_SHIM")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn cef_real_dmabuf_fd_enabled() -> bool {
    std::env::var("LERTIVAINT_CEF_REAL_DMABUF_FD")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Navigate and capture the first `OnPaint` view buffer (BGRA).
pub fn navigate_osr_paint(
    url: &str,
    timeout_ms: c_int,
) -> Result<(u32, u32, Vec<u8>), CefShimError> {
    navigate_osr_paint_with_accel(url, timeout_ms).map(|(w, h, b, _, _)| (w, h, b))
}

/// Last `OnTitleChange` text from the native shim after `navigate_osr_paint*`.
pub fn last_document_title_from_shim() -> Option<String> {
    let l = lib().ok()?;
    l.last_document_title()
}

/// Optional dup'd dma-buf fd from shim `OnAcceleratedPaint` spike (Linux).
fn paint_capture_from_shim<F>(invoke: F) -> Result<OsrPaintCapture, CefShimError>
where
    F: FnOnce(
        Option<OnPaintCCallback>,
        Option<OnAccelCCallback>,
        *mut c_void,
    ) -> ShimPaintInvokeResult,
{
    let capture = Mutex::new(PaintCapture::default());
    let l = lib()?;
    let user = &capture as *const _ as *mut std::ffi::c_void;
    let use_accel = cef_accelerated_shim_enabled();
    let status = with_cef_message_loop(|| {
        invoke(
            Some(paint_trampoline),
            use_accel.then_some(accel_trampoline),
            user,
        )
    })?;
    if status.ok == 0 {
        let msg = cstr_lossy(&status.message);
        return Err(CefShimError::ShimFailed(msg));
    }
    let guard = capture
        .lock()
        .map_err(|_| CefShimError::ShimFailed("lock poison".into()))?;
    let width = guard.width;
    let height = guard.height;
    let bytes = guard
        .bytes
        .clone()
        .ok_or_else(|| CefShimError::ShimFailed("paint callback missing".into()))?;
    let document_title = l.last_document_title();
    Ok((width, height, bytes, guard.accel_fd, document_title))
}

/// Cached frame replay — no navigation (B3).
pub fn repaint_osr_cached_with_accel() -> Result<OsrPaintCapture, CefShimError> {
    paint_capture_from_shim(|paint, accel, user| {
        let l = lib()?;
        l.repaint_cached(paint.unwrap_or(paint_trampoline), accel, user)
    })
}

/// Optional dup'd dma-buf fd from shim `OnAcceleratedPaint` spike (Linux).
pub fn navigate_osr_paint_with_accel(
    url: &str,
    timeout_ms: c_int,
) -> Result<OsrPaintCapture, CefShimError> {
    paint_capture_from_shim(|paint, accel, user| {
        let l = lib()?;
        let paint_cb = Some(paint.unwrap_or(paint_trampoline));
        let status = if let Some(accel_cb) = accel {
            l.navigate2(url, paint_cb, Some(accel_cb), user, timeout_ms)
        } else {
            l.navigate(url, paint_cb, user, timeout_ms)
        };
        Ok(status)
    })
}

#[derive(Default)]
struct PaintCapture {
    width: u32,
    height: u32,
    bytes: Option<Vec<u8>>,
    accel_fd: Option<i32>,
}

unsafe extern "C" fn paint_trampoline(
    user: *mut std::ffi::c_void,
    bgra: *const u8,
    width: c_int,
    height: c_int,
) {
    if user.is_null() || bgra.is_null() || width <= 0 || height <= 0 {
        return;
    }
    let cap = unsafe { &*(user as *const Mutex<PaintCapture>) };
    if let Ok(mut guard) = cap.lock() {
        let w = width as u32;
        let h = height as u32;
        let len = usize::try_from(w)
            .unwrap_or(0)
            .saturating_mul(usize::try_from(h).unwrap_or(0))
            .saturating_mul(4);
        if len == 0 {
            return;
        }
        let slice = unsafe { std::slice::from_raw_parts(bgra, len) };
        guard.width = w;
        guard.height = h;
        guard.bytes = Some(slice.to_vec());
    }
}

unsafe extern "C" fn accel_trampoline(
    user: *mut std::ffi::c_void,
    dma_buf_fd: c_int,
    _width: c_int,
    _height: c_int,
    _fourcc: u32,
) {
    if user.is_null() || dma_buf_fd < 0 {
        return;
    }
    #[cfg(target_os = "linux")]
    {
        let cap = unsafe { &*(user as *const Mutex<PaintCapture>) };
        if let Ok(mut guard) = cap.lock() {
            let dup_fd = unsafe { libc::dup(dma_buf_fd) };
            if dup_fd >= 0 {
                if cef_real_dmabuf_fd_enabled() {
                    let flags = unsafe { libc::fcntl(dup_fd, libc::F_GETFD) };
                    if flags >= 0 {
                        guard.accel_fd = Some(dup_fd);
                    } else {
                        unsafe {
                            libc::close(dup_fd);
                        }
                    }
                } else {
                    guard.accel_fd = Some(dup_fd);
                }
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (user, dma_buf_fd);
    }
}

/// UD1.5 — ilet OSR girdisini canlı CEF tarayıcısına (shim ≥ `send_input`).
pub fn send_osr_input(
    kind: &str,
    x_permille: i32,
    y_permille: i32,
    key: Option<&str>,
) -> Result<(), CefShimError> {
    if !INIT.load(Ordering::Acquire) {
        let cef_root = std::env::var("LERTIVAINT_CEF_ROOT")
            .or_else(|_| std::env::var("LERTIVAINT_MACOS_CEF_STAGE_DIR"))
            .unwrap_or_else(|_| "third_party/cef".to_string());
        init(cef_root.as_str())?;
    }
    let l = lib()?;
    let status = with_cef_message_loop(|| {
        l.send_input(kind, x_permille, y_permille, key.filter(|k| !k.is_empty()))
    })?;
    if status.ok == 0 {
        return Err(CefShimError::ShimFailed(cstr_lossy(&status.message)));
    }
    do_message_loop_work();
    Ok(())
}

/// Pump CEF when `cef-embed` is active (no-op if shim not initialized).
pub fn do_message_loop_work() {
    if !INIT.load(Ordering::Acquire) {
        return;
    }
    with_cef_message_loop(|| {
        if let Ok(l) = lib() {
            l.do_message_loop_work();
        }
    });
}

/// Shell viewport (DIP) + DPR → CEF `GetViewRect` / `WasResized`.
pub fn set_osr_view(width: i32, height: i32, device_scale: f32) -> Result<(), CefShimError> {
    if width <= 0 || height <= 0 {
        return Ok(());
    }
    if !INIT.load(Ordering::Acquire) {
        return Ok(());
    }
    use std::sync::Mutex;
    static LAST: Mutex<Option<(i32, i32, f32)>> = Mutex::new(None);
    let scale = device_scale.clamp(1.0, 3.0);
    if LAST
        .lock()
        .ok()
        .and_then(|g| *g)
        .is_some_and(|p| p == (width, height, scale))
    {
        return Ok(());
    }
    with_cef_message_loop(|| {
        let l = lib()?;
        if !l.set_view(width, height, scale) {
            return Err(CefShimError::MissingShim("lertiva_cef_osr_set_view".into()));
        }
        if let Ok(mut g) = LAST.lock() {
            *g = Some((width, height, scale));
        }
        Ok(())
    })
}

pub fn shutdown() {
    if !INIT.load(Ordering::Acquire) {
        return;
    }
    if let Ok(l) = lib() {
        l.shutdown();
    }
    INIT.store(false, Ordering::Release);
}

fn cstr_lossy(buf: &[c_char]) -> String {
    let ptr = buf.as_ptr();
    if ptr.is_null() {
        return "unknown".into();
    }
    unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_shim_is_err() {
        let err = ffi::CefOsrLib::load(std::path::Path::new("/nonexistent/liblertiva_cef_osr.so"));
        assert!(matches!(err, Err(CefShimError::MissingShim(_))));
    }
}
