use super::{NavigateOutcome, PaintEngine};
use lertiva_net::Url;

#[derive(Clone, Debug)]
pub struct MockEngine {
    label: &'static str,
}

impl Default for MockEngine {
    fn default() -> Self {
        Self { label: "mock" }
    }
}

impl MockEngine {
    pub fn unavailable_cef() -> Self {
        Self {
            label: "mock-unavailable-cef",
        }
    }
}

impl PaintEngine for MockEngine {
    fn name(&self) -> &'static str {
        self.label
    }

    fn navigate(&self, url: &Url) -> NavigateOutcome {
        super::message_loop_tick(self.label);
        let frame_width = 800;
        let frame_height = 600;
        let url_str = url.to_string();
        let pipeline = if self.label.contains("cef") {
            super::osr::OsrPipeline::CefStub
        } else {
            super::osr::OsrPipeline::Mock
        };
        let full_bgra = (lertiva_core::osr_shm::enabled() || lertiva_core::osr_fd::enabled())
            .then(|| super::osr::generate_bgra_preview(&url_str, frame_width, frame_height));
        NavigateOutcome {
            title: url.host.clone(),
            paint_backend: self.label.to_string(),
            cef_api_hash: None,
            frame_width,
            frame_height,
            osr: super::osr::mock_osr_for_url(&url_str, frame_width, frame_height, pipeline),
            osr_full_bgra: full_bgra,
            osr_shim_accelerated_fd: None,
        }
    }
}
