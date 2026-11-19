//! Windowless CEF via `liblertiva_cef_osr` → real `OnPaint` → IPC.

use super::{NavigateOutcome, PaintEngine};
use lertiva_cef_shim::{
    init, navigate_osr_paint_with_accel, repaint_osr_cached_with_accel, CefShimError,
    OsrPaintCapture,
};
use lertiva_net::Url;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

static SHIM_INIT: AtomicBool = AtomicBool::new(false);

pub struct CefEmbedEngine {
    shim_path: PathBuf,
}

impl CefEmbedEngine {
    pub fn try_new() -> Result<Self, CefShimError> {
        let shim_path = lertiva_cef_shim::shim_path_from_env();
        if !shim_path.is_file() {
            return Err(CefShimError::MissingShim(shim_path.display().to_string()));
        }
        Ok(Self { shim_path })
    }

    fn ensure_init(&self) -> Result<(), CefShimError> {
        if SHIM_INIT.load(Ordering::Acquire) {
            return Ok(());
        }
        let cef_root =
            std::env::var("LERTIVAINT_CEF_ROOT").unwrap_or_else(|_| "third_party/cef".to_string());
        init(cef_root.as_str())?;
        SHIM_INIT.store(true, Ordering::Release);
        Ok(())
    }
}

impl CefEmbedEngine {
    fn outcome_from_paint(
        &self,
        url: &Url,
        backend_suffix: &str,
        paint: Result<OsrPaintCapture, CefShimError>,
    ) -> NavigateOutcome {
        let url_str = url.to_string();
        match paint {
            Ok((width, height, bgra, accel_fd, cef_title)) => NavigateOutcome {
                title: super::document_title_for_navigation(url, cef_title.as_deref()),
                paint_backend: format!("cef-embed{backend_suffix}:{}", self.shim_path.display()),
                cef_api_hash: None,
                frame_width: width,
                frame_height: height,
                osr: super::cef_osr::ingest_on_paint_bgra(&url_str, width, height, &bgra),
                osr_full_bgra: ({
                    #[cfg(target_os = "macos")]
                    let store = lertiva_core::osr_shm::enabled()
                        || lertiva_core::osr_fd::enabled()
                        || std::env::var("LERTIVAINT_PRODUCTION_RENDERER")
                            .ok()
                            .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
                    #[cfg(not(target_os = "macos"))]
                    let store = lertiva_core::osr_shm::enabled() || lertiva_core::osr_fd::enabled();
                    store.then(|| bgra.clone())
                }),
                osr_shim_accelerated_fd: accel_fd,
            },
            Err(e) => {
                let label = format!("cef-embed-error:{e}");
                NavigateOutcome {
                    title: url.host.clone(),
                    paint_backend: label,
                    cef_api_hash: None,
                    frame_width: 1280,
                    frame_height: 720,
                    osr: super::osr::error_osr_placeholder(1280, 720),
                    osr_full_bgra: None,
                    osr_shim_accelerated_fd: None,
                }
            }
        }
    }
}

impl PaintEngine for CefEmbedEngine {
    fn name(&self) -> &'static str {
        "cef-embed-osr"
    }

    fn paint_tick(&self, url: &Url) -> NavigateOutcome {
        if let Err(e) = self.ensure_init() {
            return self.outcome_from_paint(url, ":paint-tick", Err(e));
        }
        super::super::osr_view::apply_to_cef_shim_if_embedded();
        lertiva_cef_shim::do_message_loop_work();
        match repaint_osr_cached_with_accel() {
            Ok(paint) => self.outcome_from_paint(url, ":paint-tick", Ok(paint)),
            Err(_) => self.navigate(url),
        }
    }

    fn navigate(&self, url: &Url) -> NavigateOutcome {
        if let Err(e) = self.ensure_init() {
            return self.outcome_from_paint(url, "", Err(e));
        }
        super::super::osr_view::apply_to_cef_shim_if_embedded();
        let url_str = url.to_string();
        let timeout = std::env::var("LERTIVAINT_CEF_OSR_TIMEOUT_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(15_000);
        self.outcome_from_paint(url, "", navigate_osr_paint_with_accel(&url_str, timeout))
    }
}
