//! Runtime `libcef` load (spike — no full embed loop).

use super::{NavigateOutcome, PaintEngine};
use lertiva_net::Url;
use libloading::Library;
use std::path::PathBuf;

type CefApiHashFn = unsafe extern "C" fn(entry: i32, version: i32) -> i32;

pub struct CefDlopenEngine {
    _lib: Library,
    api_hash: CefApiHashFn,
    lib_path: PathBuf,
}

impl CefDlopenEngine {
    pub fn try_new() -> Result<Self, String> {
        let root = std::env::var("LERTIVAINT_CEF_ROOT")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("third_party/cef"));
        let lib_path =
            locate_libcef(&root).ok_or_else(|| format!("no libcef under {}", root.display()))?;
        // SAFETY: loading platform CEF shared library; symbols validated below.
        let lib = unsafe { Library::new(&lib_path) }.map_err(|e| e.to_string())?;
        // SAFETY: CEF C API export used for version/hash probe only.
        let api_hash: CefApiHashFn = unsafe {
            *lib.get(b"cef_api_hash")
                .map_err(|e| format!("cef_api_hash missing: {e}"))?
        };
        Ok(Self {
            _lib: lib,
            api_hash,
            lib_path,
        })
    }

    fn probe_hash(&self) -> i32 {
        // entry 0, version 0 → global API hash in CEF distributions
        unsafe { (self.api_hash)(0, 0) }
    }
}

/// Placeholder for embedded CEF message loop.
pub struct CefMessagePump;

impl CefMessagePump {
    pub fn tick() {
        // Full embed: CefDoMessageLoopWork() / platform runloop integration.
    }
}

impl PaintEngine for CefDlopenEngine {
    fn name(&self) -> &'static str {
        "cef-dlopen"
    }

    fn navigate(&self, url: &Url) -> NavigateOutcome {
        CefMessagePump::tick();
        let hash = self.probe_hash();
        let frame_width = 1280;
        let frame_height = 720;
        let url_str = url.to_string();
        NavigateOutcome {
            title: format!("{} [CEF]", url.host),
            paint_backend: format!("cef:{}", self.lib_path.display()),
            cef_api_hash: Some(hash),
            frame_width,
            frame_height,
            osr: super::cef_osr::synthetic_paint_from_api_hash(
                &url_str,
                frame_width,
                frame_height,
                hash,
            ),
            osr_full_bgra: None,
            osr_shim_accelerated_fd: None,
        }
    }
}

fn locate_libcef(root: &std::path::Path) -> Option<PathBuf> {
    const NAMES: &[&str] = &["libcef.so", "libcef.dll"];
    for name in NAMES {
        let direct = root.join(name);
        if direct.is_file() {
            return Some(direct);
        }
        let nested = root.join("Release").join(name);
        if nested.is_file() {
            return Some(nested);
        }
    }
    None
}
