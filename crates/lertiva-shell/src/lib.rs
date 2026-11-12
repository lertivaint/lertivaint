//! Tab and omnibox state (UI-agnostic; Tauri/egui bind in Faz 2+).

use lertiva_bridge::{
    parse_lertiva_url, IntegrationHub, LertivaResponse, LertivaUrl, NavigationResult,
};
use lertiva_core::perf_budget::MAX_TABS_DEFAULT;
use lertiva_net::{parse_url, Scheme, Url};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TabKind {
    Web(Url),
    Lertiva {
        link: LertivaUrl,
        preview_json: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Default)]
pub struct TabRenderMeta {
    pub paint_backend: String,
    pub cef_api_hash: Option<i32>,
    pub renderer_id: u32,
    pub frame_width: u32,
    pub frame_height: u32,
    pub osr_pixel_format: String,
    pub osr_byte_len: u64,
    pub osr_checksum_hex: String,
    pub osr_preview_width: u32,
    pub osr_preview_height: u32,
    pub osr_preview_bgra_base64: String,
    pub osr_full_shm_path: Option<String>,
    pub osr_dma_buf_hint: Option<String>,
    pub osr_cef_accelerated_stub: bool,
    pub osr_accelerated_fd: Option<i32>,
}

impl TabRenderMeta {
    pub fn from_navigation(n: &NavigationResult) -> Self {
        Self {
            paint_backend: n.paint_backend.clone(),
            cef_api_hash: n.cef_api_hash,
            renderer_id: n.renderer_id,
            frame_width: n.frame_width,
            frame_height: n.frame_height,
            osr_pixel_format: n.osr_pixel_format.clone(),
            osr_byte_len: n.osr_byte_len,
            osr_checksum_hex: n.osr_checksum_hex.clone(),
            osr_preview_width: n.osr_preview_width,
            osr_preview_height: n.osr_preview_height,
            osr_preview_bgra_base64: n.osr_preview_bgra_base64.clone(),
            osr_full_shm_path: n.osr_full_shm_path.clone(),
            osr_dma_buf_hint: n.osr_dma_buf_hint.clone(),
            osr_cef_accelerated_stub: n.osr_cef_accelerated_stub,
            osr_accelerated_fd: n.osr_accelerated_fd,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tab {
    pub id: u32,
    pub kind: TabKind,
    pub title: String,
    pub render_meta: Option<TabRenderMeta>,
}

impl Tab {
    pub fn display_location(&self) -> String {
        match &self.kind {
            TabKind::Web(u) => u.to_string(),
            TabKind::Lertiva { link, .. } => link.to_string(),
        }
    }
}

#[derive(Debug)]
pub struct ShellState {
    pub tabs: Vec<Tab>,
    pub active_tab_id: u32,
    pub integrations: IntegrationHub,
    next_id: u32,
}

impl Default for ShellState {
    fn default() -> Self {
        let url = parse_url("https://example.com/").expect("static url");
        let tab = Tab {
            id: 1,
            kind: TabKind::Web(url),
            title: "Example".into(),
            render_meta: None,
        };
        Self {
            tabs: vec![tab],
            active_tab_id: 1,
            integrations: IntegrationHub::new(),
            next_id: 2,
        }
    }
}

impl ShellState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_integrations(hub: IntegrationHub) -> Self {
        let mut s = Self::new();
        s.integrations = hub;
        s
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == self.active_tab_id)
    }

    pub fn new_tab(&mut self, raw_url: &str) -> Result<u32, ShellError> {
        if self.tabs.len() >= MAX_TABS_DEFAULT {
            return Err(ShellError::TabLimitReached);
        }
        let url = normalize_navigation_url(raw_url)?;
        let id = self.next_id;
        self.next_id += 1;
        let title = url.host.clone();
        self.tabs.push(Tab {
            id,
            kind: TabKind::Web(url),
            title,
            render_meta: None,
        });
        self.active_tab_id = id;
        Ok(id)
    }

    pub fn navigate_active(&mut self, raw_url: &str) -> Result<(), ShellError> {
        let trimmed = raw_url.trim();
        if trimmed.to_ascii_lowercase().starts_with("lertiva://") {
            return self.navigate_lertiva(trimmed);
        }
        let url = normalize_navigation_url(trimmed)?;
        policy_check_top_level(&url)?;
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == self.active_tab_id)
            .ok_or(ShellError::NoActiveTab)?;
        tab.title = url.host.clone();
        tab.kind = TabKind::Web(url);
        tab.render_meta = None;
        Ok(())
    }

    pub fn set_active_render_meta(&mut self, meta: TabRenderMeta) -> Result<(), ShellError> {
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == self.active_tab_id)
            .ok_or(ShellError::NoActiveTab)?;
        tab.render_meta = Some(meta);
        Ok(())
    }

    fn navigate_lertiva(&mut self, raw: &str) -> Result<(), ShellError> {
        let link = parse_lertiva_url(raw).map_err(ShellError::Lertiva)?;
        let response: LertivaResponse = self
            .integrations
            .dispatch_str(raw)
            .map_err(ShellError::Integration)?;
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == self.active_tab_id)
            .ok_or(ShellError::NoActiveTab)?;
        tab.title = response.title;
        tab.kind = TabKind::Lertiva {
            link,
            preview_json: response.preview_json,
        };
        tab.render_meta = None;
        Ok(())
    }
}

/// User omnibox input → navigable HTTPS URL.
pub fn normalize_navigation_url(raw: &str) -> Result<Url, ShellError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ShellError::EmptyUrl);
    }
    let with_scheme = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let normalized = if with_scheme
        .split_once("://")
        .is_some_and(|(_, rest)| !rest.is_empty() && !rest.contains('/'))
    {
        format!("{with_scheme}/")
    } else {
        with_scheme
    };
    Ok(parse_url(&normalized)?)
}

/// Strict MVP: block top-level `http://` navigations.
fn policy_check_top_level(url: &Url) -> Result<(), ShellError> {
    if url.scheme == Scheme::Http {
        return Err(ShellError::InsecureNavigationBlocked);
    }
    Ok(())
}

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum ShellError {
    #[error("empty URL")]
    EmptyUrl,
    #[error("no active tab")]
    NoActiveTab,
    #[error("insecure top-level navigation blocked in strict mode")]
    InsecureNavigationBlocked,
    #[error("maximum tab count reached")]
    TabLimitReached,
    #[error(transparent)]
    Net(#[from] lertiva_net::ParseError),
    #[error(transparent)]
    Lertiva(#[from] lertiva_bridge::LertivaParseError),
    #[error(transparent)]
    Integration(#[from] lertiva_bridge::IntegrationError),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_open_example_com() {
        let mut shell = ShellState::new();
        shell.navigate_active("example.com").unwrap();
        let tab = shell.active_tab().unwrap();
        let TabKind::Web(url) = &tab.kind else {
            panic!("expected web tab");
        };
        assert_eq!(url.host, "example.com");
        assert_eq!(url.to_string(), "https://example.com/");
    }

    #[test]
    fn normalizes_bare_host() {
        let u = normalize_navigation_url("example.org").unwrap();
        assert!(u.to_string().starts_with("https://"));
    }

    #[test]
    fn lertiva_zip_navigation() {
        let hub = lertiva_integration_bootstrap::default_hub();
        let mut shell = ShellState::with_integrations(hub);
        shell
            .navigate_active("lertiva://zip/preview/bundle.zip")
            .unwrap();
        let tab = shell.active_tab().unwrap();
        let TabKind::Lertiva { preview_json, .. } = &tab.kind else {
            panic!("expected lertiva tab");
        };
        assert!(preview_json.contains("bundle.zip"));
    }
}
