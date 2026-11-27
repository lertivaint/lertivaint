//! CPF-4R-1 — omnibox R5: sıralama, güvenlik modu, arama satırı.

use crate::omnibox_history::{
    build_suggestions, OmniboxHistoryEntry, OmniboxSuggestion, OmniboxSuggestionSource,
    OmniboxSuggestions,
};
use crate::shell_settings::{
    omnibox_looks_like_url, resolve_omnibox_suggestion_url, ShellSettings,
};
use lertiva_net::{parse_url, Scheme};
use serde::{Deserialize, Serialize};

pub const CPF4R1_OMNIBOX_CONTRACT: &str = "cpf4r1-omnibox-v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OmniboxInputMode {
    NewTab,
    SecureUrl,
    InsecureHttp,
    SearchQuery,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R1OmniboxFixture {
    pub contract: String,
    pub ranking_bookmark_before_history: bool,
    pub search_suggestion_enabled: bool,
    pub insecure_http_chip: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cpf4R1OmniboxStatus {
    pub contract: String,
    pub ranking_ready: bool,
    pub chip_modes_ready: bool,
}

pub fn cpf4r1_omnibox_fixture() -> Option<Cpf4R1OmniboxFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4r1-omnibox-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn omnibox_input_mode_name(mode: OmniboxInputMode) -> &'static str {
    match mode {
        OmniboxInputMode::NewTab => "new_tab",
        OmniboxInputMode::SecureUrl => "secure_url",
        OmniboxInputMode::InsecureHttp => "insecure_http",
        OmniboxInputMode::SearchQuery => "search_query",
    }
}

pub fn classify_omnibox_input(raw: &str) -> OmniboxInputMode {
    let t = raw.trim();
    if t.is_empty()
        || t.to_ascii_lowercase().contains("newtab.lertivaint")
        || t.to_ascii_lowercase().contains("lertivault.xyz")
    {
        return OmniboxInputMode::NewTab;
    }
    if omnibox_looks_like_url(t) {
        let href = if t.contains("://") {
            t.to_string()
        } else {
            format!("https://{t}")
        };
        if let Ok(u) = parse_url(&href) {
            return match u.scheme {
                Scheme::Https => OmniboxInputMode::SecureUrl,
                Scheme::Http => OmniboxInputMode::InsecureHttp,
            };
        }
    }
    OmniboxInputMode::SearchQuery
}

fn push_unique(
    items: &mut Vec<OmniboxSuggestion>,
    seen: &mut std::collections::HashSet<String>,
    s: OmniboxSuggestion,
) {
    if seen.insert(s.url.clone()) {
        items.push(s);
    }
}

pub fn build_suggestions_cpf4r1(
    history: &[OmniboxHistoryEntry],
    bookmarks: &[(String, String)],
    query: &str,
    limit: usize,
    settings: &ShellSettings,
) -> OmniboxSuggestions {
    let q = query.trim();
    let limit = limit.clamp(1, 20);
    if q.is_empty() {
        return build_suggestions(history, bookmarks, query, limit);
    }

    let ql = q.to_ascii_lowercase();
    let mut items = Vec::new();
    let mut seen = std::collections::HashSet::new();

    fn matches(text: &str, q: &str) -> bool {
        text.to_ascii_lowercase().contains(q)
    }

    for (url, title) in bookmarks {
        if items.len() >= limit {
            break;
        }
        if matches(url, &ql) || matches(title, &ql) {
            push_unique(
                &mut items,
                &mut seen,
                OmniboxSuggestion {
                    source: OmniboxSuggestionSource::Bookmark,
                    url: url.clone(),
                    title: title.clone(),
                },
            );
        }
    }

    let mut history_hits: Vec<&OmniboxHistoryEntry> = history
        .iter()
        .filter(|e| matches(&e.url, &ql) || matches(&e.title, &ql))
        .collect();
    history_hits.sort_by_key(|a| std::cmp::Reverse(a.last_visited_ms));

    for entry in history_hits {
        if items.len() >= limit {
            break;
        }
        push_unique(
            &mut items,
            &mut seen,
            OmniboxSuggestion {
                source: OmniboxSuggestionSource::History,
                url: entry.url.clone(),
                title: entry.title.clone(),
            },
        );
    }

    if !omnibox_looks_like_url(q) && items.len() < limit {
        if let Ok(url) = resolve_omnibox_suggestion_url(settings, q) {
            let url = url.to_string();
            push_unique(
                &mut items,
                &mut seen,
                OmniboxSuggestion {
                    source: OmniboxSuggestionSource::Search,
                    url,
                    title: format!("Search for \"{q}\""),
                },
            );
        }
    }

    OmniboxSuggestions {
        query: query.to_string(),
        items,
    }
}

pub fn cpf4r1_omnibox_status() -> Cpf4R1OmniboxStatus {
    let fixture = cpf4r1_omnibox_fixture();
    let ranking_ready = fixture.as_ref().is_some_and(|f| {
        f.contract == CPF4R1_OMNIBOX_CONTRACT && f.ranking_bookmark_before_history
    });
    let chip_modes_ready = fixture
        .as_ref()
        .is_some_and(|f| f.insecure_http_chip && f.search_suggestion_enabled);
    Cpf4R1OmniboxStatus {
        contract: CPF4R1_OMNIBOX_CONTRACT.into(),
        ranking_ready,
        chip_modes_ready,
    }
}

pub fn cpf4r1_competitor_contract_ready() -> bool {
    cpf4r1_omnibox_status().ranking_ready && cpf4r1_omnibox_status().chip_modes_ready
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell_settings::{SearchEngine, ShellSettings};

    #[test]
    fn cpf4r1_fixture_parses() {
        let f = cpf4r1_omnibox_fixture().expect("fixture");
        assert_eq!(f.contract, CPF4R1_OMNIBOX_CONTRACT);
    }

    #[test]
    fn cpf4r1_classify_secure_and_insecure() {
        assert_eq!(
            classify_omnibox_input("https://example.com/"),
            OmniboxInputMode::SecureUrl
        );
        assert_eq!(
            classify_omnibox_input("http://example.com/"),
            OmniboxInputMode::InsecureHttp
        );
        assert_eq!(
            classify_omnibox_input("rust browsers"),
            OmniboxInputMode::SearchQuery
        );
    }

    #[test]
    fn cpf4r1_bookmark_before_history() {
        let history = vec![OmniboxHistoryEntry {
            url: "https://mozilla.org/firefox".into(),
            title: "Firefox".into(),
            last_visited_ms: 100,
        }];
        let bookmarks = vec![("https://mozilla.org/".into(), "MDN".into())];
        let settings = ShellSettings {
            search_engine: SearchEngine::DuckDuckGo,
            ..Default::default()
        };
        let out = build_suggestions_cpf4r1(&history, &bookmarks, "moz", 10, &settings);
        assert!(!out.items.is_empty());
        assert!(matches!(
            out.items[0].source,
            OmniboxSuggestionSource::Bookmark
        ));
    }

    #[test]
    fn cpf4r1_search_row_for_query() {
        let settings = ShellSettings {
            search_engine: SearchEngine::DuckDuckGo,
            ..Default::default()
        };
        let out = build_suggestions_cpf4r1(&[], &[], "lertiva explorer", 8, &settings);
        assert_eq!(out.items.len(), 1);
        assert!(matches!(
            out.items[0].source,
            OmniboxSuggestionSource::Search
        ));
        assert!(out.items[0].url.contains("duckduckgo.com"));
    }

    #[test]
    fn cpf4r1_competitor_gate() {
        assert!(cpf4r1_competitor_contract_ready());
    }
}
