//! Paint backends: mock (default) and optional CEF dlopen spike.

mod document_title;
mod mock;
mod osr;

pub use document_title::{document_title_for_navigation, mock_document_title};

#[cfg(feature = "cef-ffi")]
mod cef;
#[cfg(feature = "cef-embed")]
mod cef_embed;
#[cfg(feature = "cef-ffi")]
mod cef_osr;

use lertiva_net::{is_shell_embedded_page_url, Url};
use std::sync::OnceLock;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NavigateOutcome {
    pub title: String,
    pub paint_backend: String,
    pub cef_api_hash: Option<i32>,
    pub frame_width: u32,
    pub frame_height: u32,
    pub osr: osr::OsrFrameMeta,
    /// Full-resolution BGRA when SHM export is enabled.
    pub osr_full_bgra: Option<Vec<u8>>,
    /// Dup'd memfd from CEF shim accelerated callback (Linux).
    pub osr_shim_accelerated_fd: Option<i32>,
}

pub trait PaintEngine: Send + Sync {
    fn name(&self) -> &'static str;
    fn navigate(&self, url: &Url) -> NavigateOutcome;
    /// B3 — yeniden boya (CEF: önbellek / mesaj döngüsü; navigate yok).
    fn paint_tick(&self, url: &Url) -> NavigateOutcome {
        self.navigate(url)
    }
}

/// One idle tick before paint (CEF message loop).
pub fn message_loop_tick(backend_label: &str) {
    #[cfg(feature = "cef-ffi")]
    if backend_label == "cef-dlopen" {
        cef::CefMessagePump::tick();
    }
    #[cfg(feature = "cef-embed")]
    if backend_label.contains("cef-embed") {
        lertiva_cef_shim::do_message_loop_work();
    }
}

static ENGINE: OnceLock<Box<dyn PaintEngine>> = OnceLock::new();

/// Select backend from env once per process (`LERTIVAINT_PAINT_BACKEND=mock|cef`).
pub fn global_engine() -> &'static dyn PaintEngine {
    #[cfg(test)]
    {
        // Unit tests flip `LERTIVAINT_PAINT_BACKEND` / OSR env; do not cache across calls.
        return Box::leak(resolve_engine());
    }
    #[allow(unreachable_code)]
    ENGINE.get_or_init(resolve_engine).as_ref()
}

fn default_paint_backend() -> String {
    #[cfg(feature = "cef-embed")]
    {
        "cef-embed".into()
    }
    #[cfg(not(feature = "cef-embed"))]
    {
        "mock".into()
    }
}

fn resolve_engine() -> Box<dyn PaintEngine> {
    let backend =
        std::env::var("LERTIVAINT_PAINT_BACKEND").unwrap_or_else(|_| default_paint_backend());
    let use_embed = backend.eq_ignore_ascii_case("cef-embed");
    if use_embed {
        #[cfg(feature = "cef-embed")]
        {
            if let Ok(engine) = cef_embed::CefEmbedEngine::try_new() {
                return Box::new(engine);
            }
        }
        return Box::new(mock::MockEngine::cef_embed_unavailable());
    }
    if backend.eq_ignore_ascii_case("mock") {
        return Box::new(mock::MockEngine::default());
    }
    if backend.eq_ignore_ascii_case("cef") {
        #[cfg(feature = "cef-ffi")]
        {
            if let Ok(engine) = cef::CefDlopenEngine::try_new() {
                return Box::new(engine);
            }
        }
        return Box::new(mock::MockEngine::cef_embed_unavailable());
    }
    #[cfg(feature = "cef-embed")]
    return Box::new(mock::MockEngine::cef_embed_unavailable());
    #[cfg(not(feature = "cef-embed"))]
    Box::new(mock::MockEngine::default())
}

fn shell_ntp_skip_outcome() -> NavigateOutcome {
    NavigateOutcome {
        title: "New Tab".into(),
        paint_backend: "shell-ntp:cef-skipped".into(),
        cef_api_hash: None,
        frame_width: 0,
        frame_height: 0,
        osr: osr::OsrFrameMeta {
            pixel_format: "none".into(),
            byte_len: 0,
            checksum_hex: String::new(),
            preview_width: 0,
            preview_height: 0,
            preview_bgra_base64: String::new(),
        },
        osr_full_bgra: None,
        osr_shim_accelerated_fd: None,
    }
}

pub fn navigate_with_global(url: &Url) -> NavigateOutcome {
    if is_shell_embedded_page_url(&url.to_string()) {
        return shell_ntp_skip_outcome();
    }
    global_engine().navigate(url)
}

pub fn paint_tick_with_global(url: &Url) -> NavigateOutcome {
    if is_shell_embedded_page_url(&url.to_string()) {
        return shell_ntp_skip_outcome();
    }
    global_engine().paint_tick(url)
}
