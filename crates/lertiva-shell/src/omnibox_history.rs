//! S7 — omnibox visit history and typed suggestions (bookmarks + history).

use serde::{Deserialize, Serialize};

/// CPF-4 Chrome W16 — senkron geçmiş derinliği (Chrome omnibox ölçeği).
pub const CPF4_OMNIBOX_SYNC_HISTORY_DEPTH: usize = 512;

const MAX_ENTRIES: usize = CPF4_OMNIBOX_SYNC_HISTORY_DEPTH;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OmniboxSuggestionSource {
    History,
    Bookmark,
    /// CPF-4R-1 — arama motoru satırı (typed search).
    Search,
    /// CPF-4 W16 — zengin arama (top hit / related).
    RichSearch,
    /// CPF-4 W16 — entity satırı (maps, translate, …).
    Entity,
    /// CPF-4 W16 — Lens görsel arama kısayolu.
    Lens,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OmniboxHistoryEntry {
    pub url: String,
    pub title: String,
    /// S14 — wall-clock ms for history panel ordering.
    #[serde(default)]
    pub last_visited_ms: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OmniboxSuggestion {
    pub source: OmniboxSuggestionSource,
    pub url: String,
    pub title: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct OmniboxSuggestions {
    pub query: String,
    pub items: Vec<OmniboxSuggestion>,
}

pub fn record_visit(history: &mut Vec<OmniboxHistoryEntry>, url: &str, title: &str) {
    let url = url.trim();
    if url.is_empty() {
        return;
    }
    let title = {
        let t = title.trim();
        if t.is_empty() {
            url.to_string()
        } else {
            t.to_string()
        }
    };
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    history.retain(|e| e.url != url);
    history.insert(
        0,
        OmniboxHistoryEntry {
            url: url.to_string(),
            title,
            last_visited_ms: now_ms,
        },
    );
    history.truncate(MAX_ENTRIES);
}

pub fn update_title_for_url(history: &mut [OmniboxHistoryEntry], url: &str, title: &str) {
    let title = title.trim();
    if title.is_empty() {
        return;
    }
    if let Some(entry) = history.iter_mut().find(|e| e.url == url) {
        entry.title = title.to_string();
    }
}

fn query_matches(text: &str, q: &str) -> bool {
    text.to_ascii_lowercase().contains(q)
}

pub fn build_suggestions(
    history: &[OmniboxHistoryEntry],
    bookmarks: &[(String, String)],
    query: &str,
    limit: usize,
) -> OmniboxSuggestions {
    let q = query.trim().to_ascii_lowercase();
    let limit = limit.clamp(1, 20);
    let mut items = Vec::new();
    let mut seen_urls = std::collections::HashSet::new();

    if q.is_empty() {
        for entry in history.iter().take(limit) {
            if seen_urls.insert(entry.url.clone()) {
                items.push(OmniboxSuggestion {
                    source: OmniboxSuggestionSource::History,
                    url: entry.url.clone(),
                    title: entry.title.clone(),
                });
            }
        }
        return OmniboxSuggestions {
            query: query.to_string(),
            items,
        };
    }

    for entry in history {
        if items.len() >= limit {
            break;
        }
        if (query_matches(&entry.url, &q) || query_matches(&entry.title, &q))
            && seen_urls.insert(entry.url.clone())
        {
            items.push(OmniboxSuggestion {
                source: OmniboxSuggestionSource::History,
                url: entry.url.clone(),
                title: entry.title.clone(),
            });
        }
    }
    for (url, title) in bookmarks {
        if items.len() >= limit {
            break;
        }
        if (query_matches(url, &q) || query_matches(title, &q)) && seen_urls.insert(url.clone()) {
            items.push(OmniboxSuggestion {
                source: OmniboxSuggestionSource::Bookmark,
                url: url.clone(),
                title: title.clone(),
            });
        }
    }

    OmniboxSuggestions {
        query: query.to_string(),
        items,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s7_record_dedupes_and_caps() {
        let mut h = Vec::new();
        record_visit(&mut h, "https://a.example/", "A");
        record_visit(&mut h, "https://b.example/", "B");
        record_visit(&mut h, "https://a.example/", "A2");
        assert_eq!(h.len(), 2);
        assert_eq!(h[0].title, "A2");
    }

    #[test]
    fn s7_suggestions_match_bookmark_and_history() {
        let history = vec![OmniboxHistoryEntry {
            url: "https://example.com/docs".into(),
            title: "Example Docs".into(),
            last_visited_ms: 0,
        }];
        let bookmarks = vec![("https://mozilla.org/".into(), "MDN".into())];
        let out = build_suggestions(&history, &bookmarks, "moz", 10);
        assert_eq!(out.items.len(), 1);
        assert!(matches!(
            out.items[0].source,
            OmniboxSuggestionSource::Bookmark
        ));
        let out2 = build_suggestions(&history, &bookmarks, "doc", 10);
        assert_eq!(out2.items[0].url, "https://example.com/docs");
    }
}
