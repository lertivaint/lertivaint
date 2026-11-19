use libloading::Library;
use std::ffi::{c_char, c_int, c_void, CString};
use std::path::Path;

use crate::CefShimError;

pub type OnPaintFn =
    unsafe extern "C" fn(user: *mut c_void, bgra: *const u8, width: c_int, height: c_int);

pub type OnAcceleratedPaintFn = unsafe extern "C" fn(
    user: *mut c_void,
    dma_buf_fd: c_int,
    width: c_int,
    height: c_int,
    drm_fourcc: u32,
);

#[repr(C)]
pub struct LertivaCefStatus {
    pub ok: i32,
    pub message: [c_char; 256],
}

type InitFn = unsafe extern "C" fn(*const c_char) -> LertivaCefStatus;
type Init2Fn =
    unsafe extern "C" fn(*const c_char, *const c_char, c_int, *mut *mut c_char) -> LertivaCefStatus;
type TryExecuteFn = unsafe extern "C" fn(c_int, *mut *mut c_char) -> c_int;
type NavigateFn =
    unsafe extern "C" fn(*const c_char, OnPaintFn, *mut c_void, c_int) -> LertivaCefStatus;
type Navigate2Fn = unsafe extern "C" fn(
    *const c_char,
    OnPaintFn,
    OnAcceleratedPaintFn,
    *mut c_void,
    c_int,
) -> LertivaCefStatus;
type PumpFn = unsafe extern "C" fn();
type ShutdownFn = unsafe extern "C" fn();
type LastDocumentTitleFn = unsafe extern "C" fn() -> *const c_char;
type RepaintCachedFn =
    unsafe extern "C" fn(OnPaintFn, OnAcceleratedPaintFn, *mut c_void) -> LertivaCefStatus;
type SendInputFn =
    unsafe extern "C" fn(*const c_char, c_int, c_int, *const c_char) -> LertivaCefStatus;
type SetViewFn = unsafe extern "C" fn(c_int, c_int, f32);

pub struct CefOsrLib {
    _lib: Library,
    init: InitFn,
    init2: Option<Init2Fn>,
    try_execute: Option<TryExecuteFn>,
    navigate: NavigateFn,
    navigate2: Option<Navigate2Fn>,
    #[allow(dead_code)]
    pump: PumpFn,
    shutdown: ShutdownFn,
    last_document_title: Option<LastDocumentTitleFn>,
    repaint_cached: Option<RepaintCachedFn>,
    send_input: Option<SendInputFn>,
    set_view: Option<SetViewFn>,
}

impl CefOsrLib {
    pub fn load(path: &Path) -> Result<Self, CefShimError> {
        let path_display = path.display().to_string();
        // SAFETY: loading developer-built shim next to libcef.
        let lib = unsafe { Library::new(path) }
            .map_err(|_| CefShimError::MissingShim(path_display.clone()))?;
        #[cfg(target_os = "macos")]
        {
            // SAFETY: mac bootstrap before any CEF API in this process (idempotent).
            if let Ok(bootstrap) =
                unsafe { lib.get::<unsafe extern "C" fn()>(b"lertiva_cef_osr_mac_bootstrap") }
            {
                unsafe { bootstrap() };
            }
        }
        // SAFETY: symbols verified by native build.
        unsafe {
            Ok(Self {
                init: *lib
                    .get::<InitFn>(b"lertiva_cef_osr_init")
                    .map_err(|e| CefShimError::MissingShim(format!("{path_display}: {e}")))?,
                init2: lib
                    .get::<Init2Fn>(b"lertiva_cef_osr_init2")
                    .ok()
                    .map(|s| *s),
                try_execute: lib
                    .get::<TryExecuteFn>(b"lertiva_cef_osr_try_execute_subprocess")
                    .ok()
                    .map(|s| *s),
                navigate: *lib
                    .get::<NavigateFn>(b"lertiva_cef_osr_navigate")
                    .map_err(|e| CefShimError::MissingShim(format!("{path_display}: {e}")))?,
                navigate2: lib
                    .get::<Navigate2Fn>(b"lertiva_cef_osr_navigate2")
                    .ok()
                    .map(|s| *s),
                pump: *lib
                    .get::<PumpFn>(b"lertiva_cef_osr_do_message_loop_work")
                    .map_err(|e| CefShimError::MissingShim(format!("{path_display}: {e}")))?,
                shutdown: *lib
                    .get::<ShutdownFn>(b"lertiva_cef_osr_shutdown")
                    .map_err(|e| CefShimError::MissingShim(format!("{path_display}: {e}")))?,
                last_document_title: lib
                    .get::<LastDocumentTitleFn>(b"lertiva_cef_osr_last_document_title")
                    .ok()
                    .map(|s| *s),
                repaint_cached: lib
                    .get::<RepaintCachedFn>(b"lertiva_cef_osr_repaint_cached")
                    .ok()
                    .map(|s| *s),
                send_input: lib
                    .get::<SendInputFn>(b"lertiva_cef_osr_send_input")
                    .ok()
                    .map(|s| *s),
                set_view: lib
                    .get::<SetViewFn>(b"lertiva_cef_osr_set_view")
                    .ok()
                    .map(|s| *s),
                _lib: lib,
            })
        }
    }

    pub fn init(&self, cef_root: &str) -> LertivaCefStatus {
        let c_root = CString::new(cef_root).expect("cef_root");
        // SAFETY: C ABI.
        unsafe { (self.init)(c_root.as_ptr()) }
    }

    pub fn init2(
        &self,
        cef_root: &str,
        subprocess_path: Option<&str>,
        argv: &[CString],
    ) -> LertivaCefStatus {
        let c_root = CString::new(cef_root).expect("cef_root");
        let c_sub = subprocess_path.map(|p| CString::new(p).expect("subprocess_path"));
        let sub_ptr = c_sub
            .as_ref()
            .map(|s| s.as_ptr())
            .unwrap_or(std::ptr::null());
        let mut ptrs: Vec<*mut c_char> = argv.iter().map(|s| s.as_ptr() as *mut c_char).collect();
        let argc = ptrs.len() as c_int;
        if let Some(init2) = self.init2 {
            // SAFETY: C ABI; argv pointers valid for call.
            return unsafe { init2(c_root.as_ptr(), sub_ptr, argc, ptrs.as_mut_ptr()) };
        }
        self.init(cef_root)
    }

    pub fn try_execute_subprocess(&self, argv: &[CString]) -> Option<i32> {
        let try_execute = self.try_execute?;
        let mut ptrs: Vec<*mut c_char> = argv.iter().map(|s| s.as_ptr() as *mut c_char).collect();
        let argc = ptrs.len() as c_int;
        // SAFETY: C ABI.
        let code = unsafe { try_execute(argc, ptrs.as_mut_ptr()) };
        if code >= 0 {
            Some(code)
        } else {
            None
        }
    }

    pub fn navigate(
        &self,
        url: &str,
        on_paint: Option<OnPaintFn>,
        user: *mut c_void,
        timeout_ms: c_int,
    ) -> LertivaCefStatus {
        let c_url = CString::new(url).expect("url");
        let cb = on_paint.unwrap_or(paint_noop as OnPaintFn);
        // SAFETY: callback obeys C ABI; `user` valid for call duration.
        unsafe { (self.navigate)(c_url.as_ptr(), cb, user, timeout_ms) }
    }

    pub fn navigate2(
        &self,
        url: &str,
        on_paint: Option<OnPaintFn>,
        on_accelerated: Option<OnAcceleratedPaintFn>,
        user: *mut c_void,
        timeout_ms: c_int,
    ) -> LertivaCefStatus {
        let c_url = CString::new(url).expect("url");
        let paint = on_paint.unwrap_or(paint_noop as OnPaintFn);
        let Some(navigate2) = self.navigate2 else {
            return self.navigate(url, on_paint, user, timeout_ms);
        };
        let accel = on_accelerated.unwrap_or(accel_noop as OnAcceleratedPaintFn);
        // SAFETY: C ABI.
        unsafe { navigate2(c_url.as_ptr(), paint, accel, user, timeout_ms) }
    }

    pub fn shutdown(&self) {
        // SAFETY: C ABI.
        unsafe { (self.shutdown)() };
    }

    /// UTF-8 title from the last successful `navigate*` (shim ≥ OnTitleChange).
    pub fn last_document_title(&self) -> Option<String> {
        let last_title = self.last_document_title?;
        // SAFETY: shim returns NUL-terminated static buffer for this navigate.
        let ptr = unsafe { last_title() };
        if ptr.is_null() {
            return None;
        }
        let cstr = unsafe { std::ffi::CStr::from_ptr(ptr) };
        let s = cstr.to_string_lossy().into_owned();
        if s.is_empty() {
            None
        } else {
            Some(s)
        }
    }

    /// Drive CEF `CefDoMessageLoopWork` (windowless OSR pump).
    pub fn do_message_loop_work(&self) {
        // SAFETY: C ABI.
        unsafe { (self.pump)() };
    }

    /// Re-deliver last `OnPaint` buffer without `load_url` (B3 paint tick).
    pub fn repaint_cached(
        &self,
        on_paint: OnPaintFn,
        on_accelerated: Option<OnAcceleratedPaintFn>,
        user: *mut c_void,
    ) -> Result<LertivaCefStatus, CefShimError> {
        let Some(repaint) = self.repaint_cached else {
            return Err(CefShimError::MissingShim(
                "lertiva_cef_osr_repaint_cached".into(),
            ));
        };
        let accel = on_accelerated.unwrap_or(accel_noop as OnAcceleratedPaintFn);
        // SAFETY: C ABI.
        Ok(unsafe { repaint(on_paint, accel, user) })
    }

    /// Forward OSR pointer/keyboard events into CEF.
    pub fn send_input(
        &self,
        kind: &str,
        x_permille: c_int,
        y_permille: c_int,
        key_utf8: Option<&str>,
    ) -> Result<LertivaCefStatus, CefShimError> {
        let Some(send) = self.send_input else {
            return Err(CefShimError::MissingShim(
                "lertiva_cef_osr_send_input".into(),
            ));
        };
        let c_kind = CString::new(kind).expect("kind");
        let c_key = key_utf8.map(|k| CString::new(k).expect("key"));
        let key_ptr = c_key
            .as_ref()
            .map(|s| s.as_ptr())
            .unwrap_or(std::ptr::null());
        // SAFETY: C ABI.
        Ok(unsafe { send(c_kind.as_ptr(), x_permille, y_permille, key_ptr) })
    }

    pub fn set_view(&self, width: c_int, height: c_int, device_scale: f32) -> bool {
        let Some(set_view) = self.set_view else {
            return false;
        };
        // SAFETY: C ABI.
        unsafe {
            set_view(width, height, device_scale);
        }
        true
    }
}

unsafe extern "C" fn paint_noop(_user: *mut c_void, _bgra: *const u8, _w: c_int, _h: c_int) {}

unsafe extern "C" fn accel_noop(
    _user: *mut c_void,
    _fd: c_int,
    _w: c_int,
    _h: c_int,
    _fourcc: u32,
) {
}
