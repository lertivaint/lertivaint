use libloading::Library;
use std::ffi::{c_char, c_int, c_void, CString};
use std::path::Path;

use crate::CefShimError;

pub type OnPaintFn =
    unsafe extern "C" fn(user: *mut c_void, bgra: *const u8, width: c_int, height: c_int);

#[repr(C)]
pub struct LertivaCefStatus {
    pub ok: i32,
    pub message: [c_char; 256],
}

type InitFn = unsafe extern "C" fn(*const c_char) -> LertivaCefStatus;
type NavigateFn =
    unsafe extern "C" fn(*const c_char, OnPaintFn, *mut c_void, c_int) -> LertivaCefStatus;
type PumpFn = unsafe extern "C" fn();
type ShutdownFn = unsafe extern "C" fn();

pub struct CefOsrLib {
    _lib: Library,
    init: InitFn,
    navigate: NavigateFn,
    #[allow(dead_code)]
    pump: PumpFn,
    shutdown: ShutdownFn,
}

impl CefOsrLib {
    pub fn load(path: &Path) -> Result<Self, CefShimError> {
        let path_display = path.display().to_string();
        // SAFETY: loading developer-built shim next to libcef.
        let lib = unsafe { Library::new(path) }
            .map_err(|_| CefShimError::MissingShim(path_display.clone()))?;
        // SAFETY: symbols verified by native build.
        unsafe {
            Ok(Self {
                init: *lib
                    .get::<InitFn>(b"lertiva_cef_osr_init")
                    .map_err(|e| CefShimError::MissingShim(format!("{path_display}: {e}")))?,
                navigate: *lib
                    .get::<NavigateFn>(b"lertiva_cef_osr_navigate")
                    .map_err(|e| CefShimError::MissingShim(format!("{path_display}: {e}")))?,
                pump: *lib
                    .get::<PumpFn>(b"lertiva_cef_osr_do_message_loop_work")
                    .map_err(|e| CefShimError::MissingShim(format!("{path_display}: {e}")))?,
                shutdown: *lib
                    .get::<ShutdownFn>(b"lertiva_cef_osr_shutdown")
                    .map_err(|e| CefShimError::MissingShim(format!("{path_display}: {e}")))?,
                _lib: lib,
            })
        }
    }

    pub fn init(&self, cef_root: &str) -> LertivaCefStatus {
        let c_root = CString::new(cef_root).expect("cef_root");
        // SAFETY: C ABI.
        unsafe { (self.init)(c_root.as_ptr()) }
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

    pub fn shutdown(&self) {
        // SAFETY: C ABI.
        unsafe { (self.shutdown)() };
    }
}

unsafe extern "C" fn paint_noop(_user: *mut c_void, _bgra: *const u8, _w: c_int, _h: c_int) {}
