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
    /// UD1.3 — kullanıcıya `cef-embed-error:*` göster; synthetic gradient yok.
    pub fn cef_embed_unavailable() -> Self {
        Self {
            label: "cef-embed-error:shim-missing",
        }
    }
}

impl PaintEngine for MockEngine {
    fn name(&self) -> &'static str {
        self.label
    }

    fn paint_tick(&self, url: &Url) -> NavigateOutcome {
        let mut out = self.navigate(url);
        if !out.paint_backend.starts_with("cef-embed-error:") {
            out.paint_backend = format!("{}:paint-tick", out.paint_backend);
        }
        out
    }

    fn navigate(&self, url: &Url) -> NavigateOutcome {
        super::message_loop_tick(self.label);
        let frame_width = 800;
        let frame_height = 600;
        let url_str = url.to_string();
        if self.label.starts_with("cef-embed-error:") {
            return NavigateOutcome {
                title: url.host.clone(),
                paint_backend: self.label.to_string(),
                cef_api_hash: None,
                frame_width,
                frame_height,
                osr: super::osr::error_osr_placeholder(frame_width, frame_height),
                osr_full_bgra: None,
                osr_shim_accelerated_fd: None,
            };
        }
        let pipeline = if self.label.contains("cef") {
            super::osr::OsrPipeline::CefStub
        } else {
            super::osr::OsrPipeline::Mock
        };
        let full_bgra = (lertiva_core::osr_shm::enabled() || lertiva_core::osr_fd::enabled())
            .then(|| super::osr::generate_bgra_preview(&url_str, frame_width, frame_height));
        NavigateOutcome {
            title: super::mock_document_title(url),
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

#[cfg(test)]
mod tests {
    use super::*;
    use lertiva_net::parse_url;

    #[test]
    fn ud13_cef_embed_error_has_no_full_bgra() {
        let engine = MockEngine::cef_embed_unavailable();
        let url = parse_url("https://example.com/").unwrap();
        let out = engine.navigate(&url);
        assert!(out.paint_backend.starts_with("cef-embed-error:"));
        assert!(out.osr_full_bgra.is_none());
        assert!(out.osr.preview_bgra_base64.is_empty());
    }
}
