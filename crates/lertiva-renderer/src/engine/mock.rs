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
        NavigateOutcome {
            title: url.host.clone(),
            paint_backend: self.label.to_string(),
            cef_api_hash: None,
        }
    }
}
