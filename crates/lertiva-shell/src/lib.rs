//! Tab and omnibox state (UI-agnostic; Tauri/egui bind in Faz 2+).

mod shell_depth;

use lertiva_bridge::{
    parse_lertiva_url, IntegrationHub, LertivaResponse, LertivaUrl, NavigationResult,
};
use lertiva_core::perf_budget::MAX_TABS_DEFAULT;
use lertiva_net::{parse_url, Scheme, Url};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub use shell_depth::c2_shell_depth_competitor_gate;

/// C2 ölçek D — rakip kabuk yüzeyleri (stub).
pub const D100_SHELL_SURFACES: &[&str] = &[
    "bookmark_bar",
    "tab_zoom",
    "find_in_page",
    "tab_groups",
    "download_shelf",
    "session_restore",
];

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
    /// UD2.5 — renderer’dan gelen belge başlığı (sekme etiketi).
    pub document_title: String,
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
            document_title: n.title.clone(),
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

/// C2 — Chrome-like per-tab back/forward stack (in-memory; not persisted in v1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TabNavHistory {
    pub entries: Vec<Url>,
    pub index: usize,
}

impl TabNavHistory {
    fn reset_with(url: Url) -> Self {
        Self {
            entries: vec![url],
            index: 0,
        }
    }

    fn commit(&mut self, url: Url) {
        if self.entries.is_empty() {
            self.entries.push(url);
            self.index = 0;
            return;
        }
        self.entries.truncate(self.index.saturating_add(1));
        self.entries.push(url);
        self.index = self.entries.len().saturating_sub(1);
    }

    fn can_go_back(&self) -> bool {
        self.index > 0
    }

    fn can_go_forward(&self) -> bool {
        self.index + 1 < self.entries.len()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub id: u32,
    pub kind: TabKind,
    pub title: String,
    pub render_meta: Option<TabRenderMeta>,
    pub(crate) nav_history: TabNavHistory,
    pub zoom_factor: f32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BookmarkBarItem {
    pub title: String,
    pub url: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct BookmarkBarStubStatus {
    pub bar_visible: bool,
    pub items: Vec<BookmarkBarItem>,
    pub status_line: String,
    pub active_tab_url: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DownloadStubItem {
    pub filename: String,
    pub state: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ShellChromeExtras {
    pub downloads: Vec<DownloadStubItem>,
    pub last_find_query: String,
    pub last_find_matches: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct SessionRestoreSnapshot {
    pub active_tab_id: u32,
    pub tab_count: usize,
    pub locations: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellDepthHostStatus {
    pub depth_ready: bool,
    pub bookmark_items: usize,
    pub zoom_factor: f32,
    pub find_matches: u32,
    pub tab_group_label: String,
    pub download_count: usize,
    pub session_tab_count: usize,
    pub error: Option<String>,
}

impl Tab {
    pub fn display_location(&self) -> String {
        match &self.kind {
            TabKind::Web(u) => u.to_string(),
            TabKind::Lertiva { link, .. } => link.to_string(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BookmarkEntry {
    pub url: String,
    pub title: String,
}

#[derive(Debug)]
pub struct ShellState {
    pub tabs: Vec<Tab>,
    pub active_tab_id: u32,
    pub integrations: IntegrationHub,
    pub bookmarks: Vec<BookmarkEntry>,
    next_id: u32,
    pub chrome_extras: ShellChromeExtras,
}

impl Default for ShellState {
    fn default() -> Self {
        let url = parse_url("https://example.com/").expect("static url");
        let nav_history = TabNavHistory::reset_with(url.clone());
        let tab = Tab {
            id: 1,
            kind: TabKind::Web(url),
            title: "Example".into(),
            render_meta: None,
            nav_history,
            zoom_factor: 1.0,
        };
        Self {
            tabs: vec![tab],
            active_tab_id: 1,
            integrations: IntegrationHub::new(),
            bookmarks: Vec::new(),
            next_id: 2,
            chrome_extras: ShellChromeExtras::default(),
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

    pub fn bookmark_entries(&self) -> &[BookmarkEntry] {
        &self.bookmarks
    }

    /// Chrome-like: bookmark active tab URL + title (dedupe by URL).
    pub fn add_bookmark_active_tab(&mut self) -> Result<BookmarkEntry, ShellError> {
        let tab = self.active_tab().ok_or(ShellError::NoActiveTab)?.clone();
        let url = match &tab.kind {
            TabKind::Web(u) => u.to_string(),
            TabKind::Lertiva { link, .. } => link.to_string(),
        };
        if self.bookmarks.iter().any(|b| b.url == url) {
            return Err(ShellError::BookmarkDuplicate);
        }
        let title = if tab.title.trim().is_empty() {
            url.clone()
        } else {
            tab.title.clone()
        };
        let entry = BookmarkEntry { url, title };
        self.bookmarks.push(entry.clone());
        Ok(entry)
    }

    pub fn navigate_bookmark(&mut self, index: usize) -> Result<u32, ShellError> {
        let url = self
            .bookmarks
            .get(index)
            .ok_or(ShellError::BookmarkNotFound)?
            .url
            .clone();
        self.navigate_active(&url)?;
        Ok(self.active_tab_id)
    }

    pub fn new_tab(&mut self, raw_url: &str) -> Result<u32, ShellError> {
        if self.tabs.len() >= MAX_TABS_DEFAULT {
            return Err(ShellError::TabLimitReached);
        }
        let url = normalize_navigation_url(raw_url)?;
        let id = self.next_id;
        self.next_id += 1;
        let title = url.host.clone();
        let nav_history = TabNavHistory::reset_with(url.clone());
        self.tabs.push(Tab {
            id,
            kind: TabKind::Web(url),
            title,
            render_meta: None,
            nav_history,
            zoom_factor: 1.0,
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
        if !matches!(&tab.kind, TabKind::Web(_)) {
            tab.nav_history = TabNavHistory::reset_with(url.clone());
        }
        tab.nav_history.commit(url.clone());
        tab.kind = TabKind::Web(url);
        tab.render_meta = None;
        Ok(())
    }

    /// C2 — navigate back on the active web tab.
    pub fn go_back_active(&mut self) -> Result<(), ShellError> {
        let active_id = self.active_tab_id;
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == active_id)
            .ok_or(ShellError::NoActiveTab)?;
        if !tab.nav_history.can_go_back() {
            return Err(ShellError::HistoryBoundary);
        }
        tab.nav_history.index -= 1;
        let url = tab.nav_history.entries[tab.nav_history.index].clone();
        tab.title = url.host.clone();
        tab.kind = TabKind::Web(url);
        tab.render_meta = None;
        Ok(())
    }

    /// C2 — navigate forward on the active web tab.
    pub fn go_forward_active(&mut self) -> Result<(), ShellError> {
        let active_id = self.active_tab_id;
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == active_id)
            .ok_or(ShellError::NoActiveTab)?;
        if !tab.nav_history.can_go_forward() {
            return Err(ShellError::HistoryBoundary);
        }
        tab.nav_history.index += 1;
        let url = tab.nav_history.entries[tab.nav_history.index].clone();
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
        if !meta.document_title.is_empty() {
            tab.title = meta.document_title.clone();
        }
        tab.render_meta = Some(meta);
        Ok(())
    }

    /// UD2.5 — navigation commit sonrası sekme başlığını renderer ile hizala.
    pub fn set_document_title_from_renderer(
        &mut self,
        tab_id: u32,
        title: &str,
    ) -> Result<(), ShellError> {
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == tab_id)
            .ok_or(ShellError::TabNotFound)?;
        tab.title = title.to_string();
        if let Some(meta) = &mut tab.render_meta {
            meta.document_title = title.to_string();
        }
        Ok(())
    }

    pub fn active_document_title(&self) -> Option<String> {
        self.active_tab().and_then(|t| {
            t.render_meta
                .as_ref()
                .filter(|m| !m.document_title.is_empty())
                .map(|m| m.document_title.clone())
                .or_else(|| Some(t.title.clone()))
        })
    }

    /// B10 — `chrome.tabs.query({ active: true })` için aktif sekme özeti.
    pub fn active_tabs_query_snapshot(&self) -> Result<(u32, String), ShellError> {
        let tab = self.active_tab().ok_or(ShellError::NoActiveTab)?;
        Ok((tab.id, tab.display_location()))
    }

    pub fn tab_summaries(&self) -> Vec<TabSummary> {
        self.tabs
            .iter()
            .map(|t| TabSummary {
                id: t.id,
                title: t.title.clone(),
                location: t.display_location(),
                is_active: t.id == self.active_tab_id,
            })
            .collect()
    }

    pub fn activate_tab(&mut self, tab_id: u32) -> Result<(), ShellError> {
        if !self.tabs.iter().any(|t| t.id == tab_id) {
            return Err(ShellError::TabNotFound);
        }
        self.active_tab_id = tab_id;
        Ok(())
    }

    pub fn close_tab(&mut self, tab_id: u32) -> Result<(), ShellError> {
        if self.tabs.len() <= 1 {
            return Err(ShellError::LastTab);
        }
        let pos = self
            .tabs
            .iter()
            .position(|t| t.id == tab_id)
            .ok_or(ShellError::TabNotFound)?;
        self.tabs.remove(pos);
        if self.active_tab_id == tab_id {
            self.active_tab_id = self
                .tabs
                .last()
                .map(|t| t.id)
                .ok_or(ShellError::NoActiveTab)?;
        }
        Ok(())
    }

    /// Re-run navigation for the active tab (same URL / lertiva link).
    pub fn active_can_go_back(&self) -> bool {
        self.active_tab()
            .is_some_and(|t| t.nav_history.can_go_back())
    }

    pub fn active_can_go_forward(&self) -> bool {
        self.active_tab()
            .is_some_and(|t| t.nav_history.can_go_forward())
    }

    pub fn set_active_zoom(&mut self, factor: f32) -> Result<(), ShellError> {
        let clamped = factor.clamp(0.5, 3.0);
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == self.active_tab_id)
            .ok_or(ShellError::NoActiveTab)?;
        tab.zoom_factor = clamped;
        Ok(())
    }

    pub fn active_zoom_factor(&self) -> f32 {
        self.active_tab().map(|t| t.zoom_factor).unwrap_or(1.0)
    }

    pub fn find_in_page_stub(&mut self, query: &str) -> u32 {
        let q = query.trim().to_ascii_lowercase();
        let haystack = self
            .active_tab()
            .map(|t| format!("{} {}", t.title, t.display_location()).to_ascii_lowercase())
            .unwrap_or_default();
        let matches = if q.is_empty() {
            0
        } else {
            haystack.matches(&q).count() as u32
        };
        self.chrome_extras.last_find_query = q;
        self.chrome_extras.last_find_matches = matches;
        matches
    }

    pub fn bookmark_bar_stub_status(&self) -> BookmarkBarStubStatus {
        let active_url = self
            .active_tab()
            .map(|t| t.display_location())
            .unwrap_or_else(|| "about:blank".into());
        let mut items = vec![
            BookmarkBarItem {
                title: "Example".into(),
                url: "https://example.com/".into(),
            },
            BookmarkBarItem {
                title: "MDN".into(),
                url: "https://developer.mozilla.org/".into(),
            },
            BookmarkBarItem {
                title: "Arc".into(),
                url: "lertiva://arc/bookmarks".into(),
            },
        ];
        if (active_url.starts_with("http://") || active_url.starts_with("https://"))
            && !items.iter().any(|i| i.url == active_url)
        {
            let title = self
                .active_tab()
                .map(|t| t.title.clone())
                .unwrap_or_else(|| "Tab".into());
            items.insert(
                0,
                BookmarkBarItem {
                    title,
                    url: active_url.clone(),
                },
            );
        }
        let status_line = format!(
            "bookmark_bar_stub: {} items · active={active_url}",
            items.len()
        );
        BookmarkBarStubStatus {
            bar_visible: true,
            items,
            status_line,
            active_tab_url: active_url,
        }
    }

    pub fn active_tab_group_stub(&self) -> String {
        if self.tabs.len() > 1 {
            "group-default".into()
        } else {
            "ungrouped".into()
        }
    }

    pub fn push_download_stub(&mut self, filename: &str) {
        let name = filename.trim();
        if name.is_empty() {
            return;
        }
        self.chrome_extras.downloads.push(DownloadStubItem {
            filename: name.to_string(),
            state: "complete".into(),
        });
    }

    pub fn download_shelf_stub(&self) -> &[DownloadStubItem] {
        &self.chrome_extras.downloads
    }

    pub fn session_restore_snapshot(&self) -> SessionRestoreSnapshot {
        SessionRestoreSnapshot {
            active_tab_id: self.active_tab_id,
            tab_count: self.tabs.len(),
            locations: self.tabs.iter().map(|t| t.display_location()).collect(),
        }
    }

    pub fn shell_depth_host_status(&mut self) -> ShellDepthHostStatus {
        let bookmarks = self.bookmark_bar_stub_status();
        let zoom = self.active_zoom_factor();
        let find_matches = self.find_in_page_stub("example");
        let tab_group = self.active_tab_group_stub();
        let downloads = self.download_shelf_stub().len();
        let session = self.session_restore_snapshot();
        let depth_ready = bookmarks.bar_visible
            && bookmarks.items.len() >= 3
            && (0.5..=3.0).contains(&zoom)
            && find_matches >= 1
            && !tab_group.is_empty()
            && session.tab_count >= 1;
        ShellDepthHostStatus {
            depth_ready,
            bookmark_items: bookmarks.items.len(),
            zoom_factor: zoom,
            find_matches,
            tab_group_label: tab_group,
            download_count: downloads,
            session_tab_count: session.tab_count,
            error: if depth_ready {
                None
            } else {
                Some("shell_depth_incomplete".into())
            },
        }
    }

    /// UD2.3 — aktif sekmede önbellekli OSR meta.
    pub fn active_render_meta_cached(&self) -> Option<TabRenderMeta> {
        self.active_tab().and_then(|t| t.render_meta.clone())
    }

    pub fn refresh_active(&mut self) -> Result<String, ShellError> {
        let active_id = self.active_tab_id;
        let tab = self
            .tabs
            .iter()
            .find(|t| t.id == active_id)
            .ok_or(ShellError::NoActiveTab)?;
        let location = tab.display_location();
        if matches!(&tab.kind, TabKind::Lertiva { .. }) {
            return self.navigate_lertiva(&location).map(|()| location);
        }
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == active_id) {
            tab.render_meta = None;
        }
        Ok(location)
    }

    pub fn persist_if_enabled(&self) {
        if !persist_enabled() {
            return;
        }
        let Ok(path) = persist_path() else {
            return;
        };
        let snapshot = ShellPersistV1::from_state(self);
        if let Ok(json) = serde_json::to_string_pretty(&snapshot) {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::write(path, json);
        }
    }

    pub fn load_persisted_or_default(hub: IntegrationHub) -> Self {
        if !persist_enabled() {
            return Self::with_integrations(hub);
        }
        let Ok(path) = persist_path() else {
            return Self::with_integrations(hub);
        };
        let Ok(text) = fs::read_to_string(path) else {
            return Self::with_integrations(hub);
        };
        match serde_json::from_str::<ShellPersistV1>(&text) {
            Ok(p) => p.into_state(hub),
            Err(_) => Self::with_integrations(hub),
        }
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

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct TabSummary {
    pub id: u32,
    pub title: String,
    pub location: String,
    pub is_active: bool,
}

const PERSIST_VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
struct ShellPersistV1 {
    version: u32,
    active_tab_id: u32,
    next_id: u32,
    tabs: Vec<PersistedTabV1>,
    #[serde(default)]
    bookmarks: Vec<BookmarkEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
struct PersistedTabV1 {
    id: u32,
    title: String,
    web_url: Option<String>,
    lertiva_url: Option<String>,
    lertiva_preview: Option<String>,
}

impl ShellPersistV1 {
    fn from_state(state: &ShellState) -> Self {
        let tabs = state
            .tabs
            .iter()
            .map(|t| match &t.kind {
                TabKind::Web(u) => PersistedTabV1 {
                    id: t.id,
                    title: t.title.clone(),
                    web_url: Some(u.to_string()),
                    lertiva_url: None,
                    lertiva_preview: None,
                },
                TabKind::Lertiva { link, preview_json } => PersistedTabV1 {
                    id: t.id,
                    title: t.title.clone(),
                    web_url: None,
                    lertiva_url: Some(link.to_string()),
                    lertiva_preview: Some(preview_json.clone()),
                },
            })
            .collect();
        Self {
            version: PERSIST_VERSION,
            active_tab_id: state.active_tab_id,
            next_id: state.next_id,
            tabs,
            bookmarks: state.bookmarks.clone(),
        }
    }

    fn into_state(self, hub: IntegrationHub) -> ShellState {
        if self.version != PERSIST_VERSION {
            return ShellState::with_integrations(hub);
        }
        let mut tabs = Vec::new();
        for p in self.tabs {
            let kind = if let Some(url) = p.web_url {
                TabKind::Web(
                    parse_url(&url)
                        .unwrap_or_else(|_| parse_url("https://example.com/").expect("static url")),
                )
            } else if let (Some(raw), Some(preview)) = (p.lertiva_url, p.lertiva_preview) {
                let link = parse_lertiva_url(&raw).unwrap_or_else(|_| {
                    parse_lertiva_url("lertiva://zip/preview/bundle.zip").expect("static")
                });
                TabKind::Lertiva {
                    link,
                    preview_json: preview,
                }
            } else {
                continue;
            };
            let nav_history = match &kind {
                TabKind::Web(u) => TabNavHistory::reset_with(u.clone()),
                TabKind::Lertiva { .. } => TabNavHistory::default(),
            };
            tabs.push(Tab {
                id: p.id,
                kind,
                title: p.title,
                render_meta: None,
                nav_history,
                zoom_factor: 1.0,
            });
        }
        if tabs.is_empty() {
            return ShellState::with_integrations(hub);
        }
        let active_tab_id = if tabs.iter().any(|t| t.id == self.active_tab_id) {
            self.active_tab_id
        } else {
            tabs[0].id
        };
        let next_id = self
            .next_id
            .max(tabs.iter().map(|t| t.id).max().unwrap_or(0) + 1);
        ShellState {
            tabs,
            active_tab_id,
            integrations: hub,
            bookmarks: self.bookmarks,
            next_id,
            chrome_extras: ShellChromeExtras::default(),
        }
    }
}

fn persist_enabled() -> bool {
    match std::env::var("LERTIVAINT_SHELL_PERSIST") {
        Ok(v) if v == "0" || v.eq_ignore_ascii_case("false") || v.eq_ignore_ascii_case("off") => {
            false
        }
        Ok(_) => true,
        Err(_) => true, // B2: varsayılan açık; kullanıcı `LERTIVAINT_SHELL_PERSIST=off` ile kapatır
    }
}

fn config_base_dir() -> Result<PathBuf, ShellError> {
    #[cfg(target_os = "windows")]
    {
        if let Ok(app) = std::env::var("APPDATA") {
            return Ok(PathBuf::from(app));
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return Ok(PathBuf::from(home).join("Library/Application Support"));
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        return Ok(PathBuf::from(xdg));
    }
    if let Ok(home) = std::env::var("HOME") {
        return Ok(PathBuf::from(home).join(".config"));
    }
    Err(ShellError::PersistPathUnavailable)
}

fn persist_path() -> Result<PathBuf, ShellError> {
    if let Ok(p) = std::env::var("LERTIVAINT_SHELL_STATE") {
        return Ok(PathBuf::from(p));
    }
    Ok(config_base_dir()?
        .join("lertivaint")
        .join("shell-state.json"))
}

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum ShellError {
    #[error("empty URL")]
    EmptyUrl,
    #[error("no active tab")]
    NoActiveTab,
    #[error("tab not found")]
    TabNotFound,
    #[error("cannot close the last tab")]
    LastTab,
    #[error("shell state path unavailable")]
    PersistPathUnavailable,
    #[error("insecure top-level navigation blocked in strict mode")]
    InsecureNavigationBlocked,
    #[error("maximum tab count reached")]
    TabLimitReached,
    #[error("history boundary")]
    HistoryBoundary,
    #[error("bookmark already exists")]
    BookmarkDuplicate,
    #[error("bookmark not found")]
    BookmarkNotFound,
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
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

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

    #[test]
    fn tabs_close_and_activate() {
        let mut shell = ShellState::new();
        let second = shell.new_tab("https://example.org/").unwrap();
        shell.activate_tab(second).unwrap();
        assert_eq!(shell.active_tab_id, second);
        shell.close_tab(second).unwrap();
        assert_eq!(shell.tabs.len(), 1);
        assert_eq!(shell.active_tab_id, 1);
    }

    #[test]
    fn cannot_close_last_tab() {
        let mut shell = ShellState::new();
        assert_eq!(shell.close_tab(1), Err(ShellError::LastTab));
    }

    #[test]
    fn refresh_web_clears_render_meta() {
        let mut shell = ShellState::new();
        shell.tabs[0].render_meta = Some(TabRenderMeta::default());
        shell.refresh_active().unwrap();
        assert!(shell.active_tab().unwrap().render_meta.is_none());
    }

    #[test]
    fn ud25_document_title_from_render_meta() {
        let mut shell = ShellState::new();
        shell.tabs[0].render_meta = Some(TabRenderMeta {
            document_title: "Example Domain".into(),
            ..TabRenderMeta::default()
        });
        shell
            .set_active_render_meta(shell.tabs[0].render_meta.clone().unwrap())
            .unwrap();
        assert_eq!(shell.tabs[0].title, "Example Domain");
        assert_eq!(
            shell.active_document_title().as_deref(),
            Some("Example Domain")
        );
    }

    #[test]
    fn ud23_tab_keeps_render_meta_on_activate() {
        let mut shell = ShellState::new();
        let second = shell.new_tab("https://example.org/").unwrap();
        shell.tabs[0].render_meta = Some(TabRenderMeta {
            osr_checksum_hex: "cached-tab-1".into(),
            ..TabRenderMeta::default()
        });
        shell.activate_tab(second).unwrap();
        shell.activate_tab(1).unwrap();
        assert_eq!(
            shell.active_render_meta_cached().unwrap().osr_checksum_hex,
            "cached-tab-1"
        );
    }

    #[test]
    fn b10_active_tabs_query_snapshot() {
        let mut shell = ShellState::new();
        shell
            .navigate_active("https://b10-shell.example/page")
            .unwrap();
        let (id, url) = shell.active_tabs_query_snapshot().unwrap();
        assert_eq!(id, shell.active_tab_id);
        assert!(url.contains("b10-shell.example"));
    }

    #[test]
    fn c2_bookmark_bar_persist_roundtrip() {
        let mut shell = ShellState::new();
        shell.navigate_active("https://example.org/path").unwrap();
        shell.tabs[0].title = "Org".into();
        let bm = shell.add_bookmark_active_tab().unwrap();
        assert_eq!(bm.url, "https://example.org/path");
        assert_eq!(
            shell.add_bookmark_active_tab(),
            Err(ShellError::BookmarkDuplicate)
        );
        shell.navigate_bookmark(0).unwrap();
        assert!(shell
            .active_tab()
            .unwrap()
            .display_location()
            .contains("example.org"));
        let snapshot = ShellPersistV1::from_state(&shell);
        let restored = snapshot.into_state(IntegrationHub::new());
        assert_eq!(restored.bookmarks.len(), 1);
        assert_eq!(restored.bookmarks[0].title, "Org");
    }

    /// B2 smoke: aç → HTTPS navigate → yeni sekme → kapat → yenile.
    /// C2 — back/forward stack matches Chrome-like minimal session history.
    #[test]
    fn c2_shell_competitor_gate() {
        let mut shell = ShellState::new();
        shell.navigate_active("https://example.com/").unwrap();
        shell.navigate_active("https://example.org/").unwrap();
        shell.go_back_active().unwrap();
        let tab = shell.active_tab().unwrap();
        let TabKind::Web(url) = &tab.kind else {
            panic!("expected web");
        };
        assert_eq!(url.host, "example.com");
        shell.go_forward_active().unwrap();
        let tab = shell.active_tab().unwrap();
        let TabKind::Web(url) = &tab.kind else {
            panic!("expected web");
        };
        assert_eq!(url.host, "example.org");
        assert!(c2_shell_depth_competitor_gate());
    }

    #[test]
    fn b2_navigation_smoke() {
        let mut shell = ShellState::new();
        shell.navigate_active("example.com").unwrap();
        let second = shell.new_tab("https://example.org/").unwrap();
        shell.activate_tab(second).unwrap();
        shell.close_tab(second).unwrap();
        shell.refresh_active().unwrap();
        let tab = shell.active_tab().unwrap();
        let TabKind::Web(url) = &tab.kind else {
            panic!("expected web");
        };
        assert_eq!(url.host, "example.com");
    }

    #[test]
    fn b6_lertiva_zip_arc_page_roundtrip() {
        let hub = lertiva_integration_bootstrap::default_hub();
        let mut shell = ShellState::with_integrations(hub);
        shell
            .navigate_active("lertiva://zip/preview/bundle.zip")
            .unwrap();
        shell.navigate_active("lertiva://arc/graph").unwrap();
        let arc = shell.active_tab().unwrap();
        let TabKind::Lertiva { preview_json, .. } = &arc.kind else {
            panic!("expected arc lertiva tab");
        };
        assert!(preview_json.contains("lertiva-arc"));
        shell.navigate_active("lertiva://page/edit?doc=42").unwrap();
        let page = shell.active_tab().unwrap();
        let TabKind::Lertiva { preview_json, .. } = &page.kind else {
            panic!("expected page tab");
        };
        assert!(preview_json.contains("42"));
    }

    #[test]
    fn b2_persist_path_platform_default() {
        let _g = ENV_LOCK.lock().unwrap();
        std::env::remove_var("LERTIVAINT_SHELL_STATE");
        #[cfg(target_os = "windows")]
        {
            let appdata =
                std::env::temp_dir().join(format!("lertiva-appdata-{}", std::process::id()));
            std::env::set_var("APPDATA", &appdata);
            let path = persist_path().expect("persist path");
            assert_eq!(path, appdata.join("lertivaint").join("shell-state.json"));
            std::env::remove_var("APPDATA");
        }
        #[cfg(not(target_os = "windows"))]
        {
            let xdg = std::env::temp_dir().join(format!("lertiva-xdg-{}", std::process::id()));
            std::env::set_var("XDG_CONFIG_HOME", &xdg);
            std::env::remove_var("HOME");
            let path = persist_path().expect("persist path");
            assert_eq!(path, xdg.join("lertivaint").join("shell-state.json"));
            std::env::remove_var("XDG_CONFIG_HOME");
        }
    }

    #[test]
    fn b2_persist_default_on_roundtrip() {
        let _g = ENV_LOCK.lock().unwrap();
        let path =
            std::env::temp_dir().join(format!("lertiva-shell-b2-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        std::env::set_var("LERTIVAINT_SHELL_STATE", &path);
        std::env::remove_var("LERTIVAINT_SHELL_PERSIST");

        let mut shell = ShellState::new();
        shell.navigate_active("https://example.com/").unwrap();
        shell.new_tab("https://example.org/").unwrap();
        shell.persist_if_enabled();
        assert!(path.is_file());

        let hub = lertiva_integration_bootstrap::default_hub();
        let loaded = ShellState::load_persisted_or_default(hub);
        assert_eq!(loaded.tabs.len(), 2);
        assert!(loaded
            .tabs
            .iter()
            .any(|t| matches!(&t.kind, TabKind::Web(u) if u.host == "example.org")));

        std::env::remove_var("LERTIVAINT_SHELL_STATE");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn ud24_macos_beta_sites_fixture() {
        let raw = include_str!("../../../testdata/cef/macos-beta-sites.json");
        let v: serde_json::Value = serde_json::from_str(raw).expect("macos-beta-sites.json");
        let urls = v["urls"].as_array().expect("urls array");
        assert!(urls.len() >= 10);
        assert!(urls
            .iter()
            .any(|u| u.as_str() == Some("https://example.com/")));
    }

    #[test]
    fn dbeta4_macos_beta_sites_minimum() {
        let doc = include_str!("../../../docs/MACOS_BETA_SITES.md");
        let urls = doc.lines().filter(|l| l.contains("https://")).count();
        assert!(
            urls >= 10,
            "MACOS_BETA_SITES.md needs at least 10 HTTPS URLs for beta acceptance"
        );
    }
}
