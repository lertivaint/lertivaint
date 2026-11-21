//! S8 — pinned tabs and strip reorder (Chrome-like boundaries).

use crate::Tab;

pub fn partition_pinned_first(tabs: &mut Vec<Tab>) {
    let mut pinned = Vec::new();
    let mut unpinned = Vec::new();
    for tab in tabs.drain(..) {
        if tab.pinned {
            pinned.push(tab);
        } else {
            unpinned.push(tab);
        }
    }
    tabs.extend(pinned);
    tabs.extend(unpinned);
}

pub fn pinned_count(tabs: &[Tab]) -> usize {
    tabs.iter().take_while(|t| t.pinned).count()
}

/// Insert `tab_id` immediately before `before_tab_id`, or at strip end when `before` is `None`.
pub fn reorder_tab(
    tabs: &mut Vec<Tab>,
    tab_id: u32,
    before_tab_id: Option<u32>,
) -> Result<(), TabStripError> {
    let from = tabs
        .iter()
        .position(|t| t.id == tab_id)
        .ok_or(TabStripError::TabNotFound)?;
    let moving_pinned = tabs[from].pinned;
    let tab = tabs.remove(from);
    let insert = match before_tab_id {
        None => tabs.len(),
        Some(bid) => tabs
            .iter()
            .position(|t| t.id == bid)
            .ok_or(TabStripError::TabNotFound)?,
    };
    let pinned_end = pinned_count(tabs);
    if moving_pinned {
        if insert > pinned_end {
            tabs.insert(from.min(tabs.len()), tab);
            return Err(TabStripError::PinBoundary);
        }
    } else if insert < pinned_end {
        tabs.insert(from.min(tabs.len()), tab);
        return Err(TabStripError::PinBoundary);
    }
    tabs.insert(insert, tab);
    Ok(())
}

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum TabStripError {
    #[error("tab not found")]
    TabNotFound,
    #[error("cannot reorder across pin boundary")]
    PinBoundary,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Tab, TabKind, TabNavHistory};
    use lertiva_net::parse_url;

    fn web_tab(id: u32, pinned: bool) -> Tab {
        let url = parse_url("https://example.com/").unwrap();
        Tab {
            id,
            kind: TabKind::Web(url),
            title: format!("T{id}"),
            render_meta: None,
            nav_history: TabNavHistory::default(),
            zoom_factor: 1.0,
            find_in_page: Default::default(),
            group_id: None,
            pinned,
            audio_muted: false,
        }
    }

    #[test]
    fn s8_reorder_respects_pin_boundary() {
        let mut tabs = vec![
            web_tab(1, true),
            web_tab(2, true),
            web_tab(3, false),
            web_tab(4, false),
        ];
        reorder_tab(&mut tabs, 4, Some(3)).unwrap();
        assert_eq!(
            tabs.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![1, 2, 4, 3]
        );
        assert!(reorder_tab(&mut tabs, 4, Some(1)).is_err());
        assert!(reorder_tab(&mut tabs, 1, Some(3)).is_err());
    }
}
