//! S14 — browsing history panel (omnibox visit log).

use crate::omnibox_history::OmniboxHistoryEntry;
use crate::ShellError;
use serde::Serialize;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct BrowsingHistoryStatus {
    pub query: String,
    pub entry_count: usize,
    pub entries: Vec<OmniboxHistoryEntry>,
}

pub fn list(
    history: &[OmniboxHistoryEntry],
    query: &str,
    limit: usize,
) -> BrowsingHistoryStatus {
    let q = query.trim().to_ascii_lowercase();
    let limit = limit.clamp(1, 128);
    let entries: Vec<_> = if q.is_empty() {
        history.iter().take(limit).cloned().collect()
    } else {
        history
            .iter()
            .filter(|e| {
                e.url.to_ascii_lowercase().contains(&q)
                    || e.title.to_ascii_lowercase().contains(&q)
            })
            .take(limit)
            .cloned()
            .collect()
    };
    BrowsingHistoryStatus {
        query: query.to_string(),
        entry_count: entries.len(),
        entries,
    }
}

pub fn clear(history: &mut Vec<OmniboxHistoryEntry>) {
    history.clear();
}

pub fn remove_url(history: &mut Vec<OmniboxHistoryEntry>, url: &str) -> Result<(), ShellError> {
    let before = history.len();
    history.retain(|e| e.url != url);
    if history.len() == before {
        return Err(ShellError::BrowsingHistoryEntryNotFound);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::omnibox_history::record_visit;

    #[test]
    fn s14_list_filter_and_clear() {
        let mut history = Vec::new();
        record_visit(&mut history, "https://a.example/", "A");
        record_visit(&mut history, "https://b.example/", "Beta");
        let panel = list(&history, "beta", 10);
        assert_eq!(panel.entry_count, 1);
        assert_eq!(panel.entries[0].url, "https://b.example/");
        clear(&mut history);
        assert!(list(&history, "", 10).entries.is_empty());
    }
}
