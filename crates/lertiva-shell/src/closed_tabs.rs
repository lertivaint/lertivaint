//! S12 (P0) — recently closed tabs (Chrome Ctrl+Shift+T).

use crate::{Tab, TabKind, TabNavHistory};
use lertiva_bridge::{parse_lertiva_url, LertivaUrl};
use lertiva_net::parse_url;
use serde::{Deserialize, Serialize};

pub const MAX_CLOSED_TABS: usize = 12;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClosedTabEntry {
    pub title: String,
    pub web_url: Option<String>,
    pub lertiva_url: Option<String>,
    pub lertiva_preview: Option<String>,
    pub zoom_factor: f32,
    pub nav_history_urls: Vec<String>,
    pub nav_history_index: usize,
    pub group_id: Option<u32>,
    pub pinned: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ClosedTabRecentEntry {
    pub title: String,
    pub url: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ClosedTabsStatus {
    pub count: usize,
    pub can_reopen: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recent: Vec<ClosedTabRecentEntry>,
}

pub fn status(stack: &[ClosedTabEntry]) -> ClosedTabsStatus {
    let count = stack.len();
    let recent: Vec<ClosedTabRecentEntry> = stack
        .iter()
        .take(8)
        .filter_map(|entry| {
            let url = entry
                .web_url
                .clone()
                .or_else(|| entry.lertiva_url.clone())?;
            Some(ClosedTabRecentEntry {
                title: if entry.title.trim().is_empty() {
                    url.clone()
                } else {
                    entry.title.clone()
                },
                url,
            })
        })
        .collect();
    ClosedTabsStatus {
        count,
        can_reopen: count > 0,
        recent,
    }
}

pub fn push_from_tab(stack: &mut Vec<ClosedTabEntry>, tab: &Tab) {
    let entry = match &tab.kind {
        TabKind::Web(u) => ClosedTabEntry {
            title: tab.title.clone(),
            web_url: Some(u.to_string()),
            lertiva_url: None,
            lertiva_preview: None,
            zoom_factor: tab.zoom_factor,
            nav_history_urls: tab.nav_history.persist_urls(),
            nav_history_index: tab.nav_history.index,
            group_id: tab.group_id,
            pinned: tab.pinned,
        },
        TabKind::Lertiva { link, preview_json } => ClosedTabEntry {
            title: tab.title.clone(),
            web_url: None,
            lertiva_url: Some(link.to_string()),
            lertiva_preview: Some(preview_json.clone()),
            zoom_factor: tab.zoom_factor,
            nav_history_urls: Vec::new(),
            nav_history_index: 0,
            group_id: tab.group_id,
            pinned: tab.pinned,
        },
    };
    stack.insert(0, entry);
    stack.truncate(MAX_CLOSED_TABS);
}

pub fn entry_to_tab(id: u32, entry: &ClosedTabEntry) -> Result<Tab, ClosedTabError> {
    let kind = if let Some(ref url) = entry.web_url {
        TabKind::Web(parse_url(url).map_err(|_| ClosedTabError::InvalidUrl)?)
    } else if let (Some(ref raw), Some(ref preview)) = (&entry.lertiva_url, &entry.lertiva_preview)
    {
        let link: LertivaUrl =
            parse_lertiva_url(raw).map_err(|_| ClosedTabError::InvalidLertiva)?;
        TabKind::Lertiva {
            link,
            preview_json: preview.clone(),
        }
    } else {
        return Err(ClosedTabError::EmptyEntry);
    };
    let nav_history = match &kind {
        TabKind::Web(u) => {
            if entry.nav_history_urls.is_empty() {
                TabNavHistory::reset_with(u.clone())
            } else {
                TabNavHistory::restore_from_persist(
                    &entry.nav_history_urls,
                    entry.nav_history_index,
                    u,
                )
            }
        }
        TabKind::Lertiva { .. } => TabNavHistory::default(),
    };
    Ok(Tab {
        id,
        kind,
        title: entry.title.clone(),
        render_meta: None,
        nav_history,
        zoom_factor: entry.zoom_factor.clamp(0.5, 3.0),
        find_in_page: crate::TabFindInPage::default(),
        group_id: entry.group_id,
        pinned: entry.pinned,
        audio_muted: false,
    })
}

#[derive(Debug, Eq, PartialEq)]
pub enum ClosedTabError {
    InvalidUrl,
    InvalidLertiva,
    EmptyEntry,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TabFindInPage, TabNavHistory};
    use lertiva_net::parse_url;

    fn sample_web_tab(id: u32, url: &str) -> Tab {
        let u = parse_url(url).unwrap();
        Tab {
            id,
            kind: TabKind::Web(u.clone()),
            title: format!("Tab {id}"),
            render_meta: None,
            nav_history: TabNavHistory::reset_with(u),
            zoom_factor: 1.25,
            find_in_page: TabFindInPage::default(),
            group_id: Some(3),
            pinned: false,
            audio_muted: false,
        }
    }

    #[test]
    fn s12_stack_lifo_and_cap() {
        let mut stack = Vec::new();
        for i in 0..15 {
            let tab = sample_web_tab(i, &format!("https://example{i}.com/"));
            push_from_tab(&mut stack, &tab);
        }
        assert_eq!(stack.len(), MAX_CLOSED_TABS);
        assert_eq!(stack[0].title, "Tab 14");
    }

    #[test]
    fn s12_push_from_tab_roundtrip() {
        let tab = sample_web_tab(2, "https://docs.example.com/path");
        let mut stack = Vec::new();
        push_from_tab(&mut stack, &tab);
        assert_eq!(stack.len(), 1);
        let restored = entry_to_tab(9, &stack[0]).unwrap();
        assert_eq!(restored.title, tab.title);
        assert!((restored.zoom_factor - 1.25).abs() < f32::EPSILON);
        assert_eq!(restored.group_id, Some(3));
    }
}
