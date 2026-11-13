//! S3 — in-page find (lertiva tab fallback; web tabs use renderer IPC).

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TabFindInPage {
    pub bar_open: bool,
    pub query: String,
    pub match_count: u32,
    /// 1-based; `0` if none.
    pub active_match: u32,
    pub renderer_sourced: bool,
    pub(crate) active_index: usize,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct FindInPageStatus {
    pub bar_open: bool,
    pub query: String,
    pub match_count: u32,
    pub active_match: u32,
    pub renderer_sourced: bool,
}

impl From<&TabFindInPage> for FindInPageStatus {
    fn from(t: &TabFindInPage) -> Self {
        Self {
            bar_open: t.bar_open,
            query: t.query.clone(),
            match_count: t.match_count,
            active_match: t.active_match,
            renderer_sourced: t.renderer_sourced,
        }
    }
}

pub fn advance_find(
    state: &mut TabFindInPage,
    haystack: &str,
    query: &str,
    forward: bool,
    match_case: bool,
    renderer_sourced: bool,
) -> FindInPageStatus {
    let trimmed = query.trim();
    let positions = match_positions(haystack, trimmed, match_case);
    let query_changed = state.query != trimmed;
    state.query = trimmed.to_string();
    state.renderer_sourced = renderer_sourced;
    state.bar_open = true;

    let count = positions.len();
    if count == 0 {
        state.active_index = 0;
        state.match_count = 0;
        state.active_match = 0;
        return FindInPageStatus::from(&*state);
    }

    if query_changed {
        state.active_index = if forward { 0 } else { count - 1 };
    } else if forward {
        state.active_index = (state.active_index + 1) % count;
    } else {
        state.active_index = (state.active_index + count - 1) % count;
    }
    state.match_count = count as u32;
    state.active_match = (state.active_index + 1) as u32;
    FindInPageStatus::from(&*state)
}

pub fn apply_renderer_result(
    state: &mut TabFindInPage,
    query: String,
    match_count: u32,
    active_match: u32,
) {
    state.bar_open = true;
    state.query = query;
    state.match_count = match_count;
    state.active_match = active_match;
    state.renderer_sourced = true;
    state.active_index = active_match.saturating_sub(1) as usize;
}

fn match_positions(haystack: &str, needle: &str, match_case: bool) -> Vec<usize> {
    if needle.is_empty() {
        return Vec::new();
    }
    let h = if match_case {
        haystack.to_string()
    } else {
        haystack.to_ascii_lowercase()
    };
    let n = if match_case {
        needle.to_string()
    } else {
        needle.to_ascii_lowercase()
    };
    let mut out = Vec::new();
    let mut start = 0;
    while let Some(pos) = h[start..].find(&n) {
        let abs = start + pos;
        out.push(abs);
        start = abs + 1.max(n.len());
    }
    out
}
