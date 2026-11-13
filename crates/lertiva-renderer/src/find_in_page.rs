//! S3 — in-page find (mock document text; CEF hooks later).

use std::sync::{LazyLock, Mutex};

static TAB_FIND: LazyLock<Mutex<std::collections::HashMap<u32, FindSession>>> =
    LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct FindSession {
    query: String,
    active_index: usize,
}

/// Haystack exposed to find (mock body until CEF `find` API).
pub fn document_search_text(url: &str, title: &str) -> String {
    let body = mock_body_snippet(url);
    format!("{title}\n{url}\n{body}")
}

fn mock_body_snippet(url: &str) -> &'static str {
    if url.contains("example.com") {
        "This domain is for use in documentation examples. Example Example example."
    } else if url.contains("example.org") {
        "Example Organization example example content for find tests."
    } else {
        "lertivaint shell find in page search document body text example."
    }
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

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FindInPageOutcome {
    pub query: String,
    pub match_count: u32,
    /// 1-based highlight index; `0` when there are no matches.
    pub active_match: u32,
}

pub fn find_in_page_tab(
    tab_id: u32,
    url: &str,
    title: &str,
    query: &str,
    forward: bool,
    match_case: bool,
) -> FindInPageOutcome {
    let trimmed = query.trim();
    let haystack = document_search_text(url, title);
    let positions = match_positions(&haystack, trimmed, match_case);

    let mut guard = TAB_FIND.lock().expect("tab find lock");
    let session = guard.entry(tab_id).or_default();

    let query_changed = session.query != trimmed;
    session.query = trimmed.to_string();

    let count = positions.len();
    if count == 0 {
        session.active_index = 0;
        return FindInPageOutcome {
            query: trimmed.to_string(),
            match_count: 0,
            active_match: 0,
        };
    }

    if query_changed {
        session.active_index = if forward { 0 } else { count - 1 };
    } else if forward {
        session.active_index = (session.active_index + 1) % count;
    } else {
        session.active_index = (session.active_index + count - 1) % count;
    }

    FindInPageOutcome {
        query: trimmed.to_string(),
        match_count: count as u32,
        active_match: (session.active_index + 1) as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s3_example_com_finds_multiple() {
        let o = find_in_page_tab(
            1,
            "https://example.com/",
            "Example Domain",
            "example",
            true,
            false,
        );
        assert!(o.match_count >= 3, "count={}", o.match_count);
        assert_eq!(o.active_match, 1);
        let next = find_in_page_tab(
            1,
            "https://example.com/",
            "Example Domain",
            "example",
            true,
            false,
        );
        assert_eq!(next.active_match, 2);
    }

    #[test]
    fn s3_empty_query_zero_matches() {
        let o = find_in_page_tab(
            2,
            "https://example.com/",
            "Example Domain",
            "  ",
            true,
            false,
        );
        assert_eq!(o.match_count, 0);
        assert_eq!(o.active_match, 0);
    }
}
