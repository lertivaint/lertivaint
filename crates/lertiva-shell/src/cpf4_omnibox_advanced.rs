//! CPF-4 Chrome %100 W16 — omnibox gelişmiş parity (zengin arama, entity/lens, geçmiş derinliği).

use crate::cpf4r1_omnibox::{build_suggestions_cpf4r1, classify_omnibox_input, OmniboxInputMode};
use crate::omnibox_history::{
    OmniboxHistoryEntry, OmniboxSuggestion, OmniboxSuggestionSource, OmniboxSuggestions,
    CPF4_OMNIBOX_SYNC_HISTORY_DEPTH,
};
use crate::shell_settings::{resolve_omnibox_suggestion_url, ShellSettings};

pub const CPF4_SHELL_CHROME_100_W16_CONTRACT: &str = "cpf4-shell-chrome-100-w16-v1";
pub const CPF4_OMNIBOX_ADVANCED_STAMP: &str = "chrome-omnibox-advanced-v1";

pub fn omnibox_sync_history_depth() -> usize {
    CPF4_OMNIBOX_SYNC_HISTORY_DEPTH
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

fn entity_suggestions(q: &str, settings: &ShellSettings) -> Vec<OmniboxSuggestion> {
    let ql = q.to_ascii_lowercase();
    let mut out = Vec::new();
    let maps_triggers = ["maps", "harita", "directions", "yol tarifi"];
    if maps_triggers.iter().any(|t| ql.contains(t)) {
        if let Ok(url) = resolve_omnibox_suggestion_url(settings, &format!("{q} maps")) {
            out.push(OmniboxSuggestion {
                source: OmniboxSuggestionSource::Entity,
                url: url.to_string(),
                title: format!("Maps — {q}"),
            });
        }
    }
    let translate_triggers = ["translate", "çevir", "translation"];
    if translate_triggers.iter().any(|t| ql.contains(t)) {
        if let Ok(url) = resolve_omnibox_suggestion_url(settings, &format!("translate {q}")) {
            out.push(OmniboxSuggestion {
                source: OmniboxSuggestionSource::Entity,
                url: url.to_string(),
                title: format!("Translate — {q}"),
            });
        }
    }
    out
}

fn lens_suggestion(q: &str, settings: &ShellSettings) -> Option<OmniboxSuggestion> {
    let ql = q.to_ascii_lowercase();
    let lens_query =
        if ql.is_empty() || ql.starts_with("lens") || ql.contains("image") || ql.contains("görsel")
        {
            if ql.starts_with("lens") {
                q.trim_start_matches("lens").trim()
            } else {
                q.trim()
            }
        } else {
            return None;
        };
    let search = if lens_query.is_empty() {
        "search by image"
    } else {
        lens_query
    };
    let Ok(url) = resolve_omnibox_suggestion_url(settings, &format!("{search} images")) else {
        return None;
    };
    Some(OmniboxSuggestion {
        source: OmniboxSuggestionSource::Lens,
        url: url.to_string(),
        title: if lens_query.is_empty() {
            "Search with Lens".to_string()
        } else {
            format!("Lens — {lens_query}")
        },
    })
}

fn rich_search_suggestions(q: &str, settings: &ShellSettings) -> Vec<OmniboxSuggestion> {
    if classify_omnibox_input(q) != OmniboxInputMode::SearchQuery {
        return Vec::new();
    }
    let trimmed = q.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    if let Ok(top) = resolve_omnibox_suggestion_url(settings, trimmed) {
        out.push(OmniboxSuggestion {
            source: OmniboxSuggestionSource::RichSearch,
            url: top.to_string(),
            title: format!("Top hit — \"{trimmed}\""),
        });
    }
    for suffix in [" overview", " reviews", " near me"] {
        let phrase = format!("{trimmed}{suffix}");
        if let Ok(url) = resolve_omnibox_suggestion_url(settings, &phrase) {
            out.push(OmniboxSuggestion {
                source: OmniboxSuggestionSource::RichSearch,
                url: url.to_string(),
                title: format!("Related — \"{phrase}\""),
            });
        }
    }
    out
}

/// CPF-4 W16 — bookmark/history + zengin arama, entity, lens.
pub fn build_suggestions_cpf4_omnibox_advanced(
    history: &[OmniboxHistoryEntry],
    bookmarks: &[(String, String)],
    query: &str,
    limit: usize,
    settings: &ShellSettings,
) -> OmniboxSuggestions {
    let limit = limit.clamp(1, 20);
    let mut base = build_suggestions_cpf4r1(history, bookmarks, query, limit, settings);
    let q = query.trim();
    if q.is_empty() {
        return base;
    }

    let mut seen: std::collections::HashSet<String> =
        base.items.iter().map(|i| i.url.clone()).collect();

    if let Some(lens) = lens_suggestion(q, settings) {
        if base.items.len() < limit {
            push_unique(&mut base.items, &mut seen, lens);
        }
    }

    for entity in entity_suggestions(q, settings) {
        if base.items.len() >= limit {
            break;
        }
        push_unique(&mut base.items, &mut seen, entity);
    }

    if classify_omnibox_input(q) == OmniboxInputMode::SearchQuery {
        for rich in rich_search_suggestions(q, settings) {
            if base.items.len() >= limit {
                break;
            }
            push_unique(&mut base.items, &mut seen, rich);
        }
    }

    base.items.truncate(limit);
    base
}

fn plan_w16_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF4_SHELL_CHROME_100.md"
    ));
    DOC.contains("verify-cpf4-shell-chrome-100-wave16.mjs") && DOC.contains("W16")
}

fn omnibox_advanced_w16_css_ready() -> bool {
    const CSS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/product-premium.css"
    ));
    CSS.contains(".omnibox-suggestion-lens")
        && CSS.contains(".omnibox-suggestion-entity")
        && CSS.contains(".omnibox-suggestion-rich_search")
        && CSS.contains(".omnibox-lens-chip")
}

fn omnibox_advanced_w16_js_ready() -> bool {
    const JS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    const MAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/main.js"
    ));
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    JS.contains("syncChromeShellChrome100W16Markers")
        && JS.contains("cpf4ShellChromeOmniboxAdvancedParityPercent")
        && JS.contains("initOmniboxLensChip")
        && JS.contains(CPF4_SHELL_CHROME_100_W16_CONTRACT)
        && JS.contains("data-cpf4-shell-chrome-omnibox-advanced-parity-percent")
        && MAIN.contains("shell_omnibox_advanced_status")
        && HTML.contains("omnibox-lens-chip")
}

pub fn cpf4_shell_chrome_100_w16_ready() -> bool {
    let _ = (
        CPF4_SHELL_CHROME_100_W16_CONTRACT,
        CPF4_OMNIBOX_ADVANCED_STAMP,
    );
    crate::cpf4_tab_advanced::cpf4_shell_chrome_100_w15_ready()
        && plan_w16_documented()
        && omnibox_advanced_w16_css_ready()
        && omnibox_advanced_w16_js_ready()
        && crate::cpf4r1_competitor_contract_ready()
        && CPF4_OMNIBOX_SYNC_HISTORY_DEPTH >= 512
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4OmniboxAdvancedStatus {
    pub contract: String,
    pub sync_history_depth: usize,
    pub rich_search_ready: bool,
    pub lens_entity_ready: bool,
}

pub fn cpf4_omnibox_advanced_status() -> Cpf4OmniboxAdvancedStatus {
    Cpf4OmniboxAdvancedStatus {
        contract: CPF4_OMNIBOX_ADVANCED_STAMP.into(),
        sync_history_depth: CPF4_OMNIBOX_SYNC_HISTORY_DEPTH,
        rich_search_ready: true,
        lens_entity_ready: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell_settings::{SearchEngine, ShellSettings};

    #[test]
    fn w16_rich_search_and_lens() {
        let settings = ShellSettings {
            search_engine: SearchEngine::DuckDuckGo,
            ..Default::default()
        };
        let out = build_suggestions_cpf4_omnibox_advanced(&[], &[], "pizza", 12, &settings);
        assert!(out
            .items
            .iter()
            .any(|i| i.source == OmniboxSuggestionSource::RichSearch));
        let lens = build_suggestions_cpf4_omnibox_advanced(&[], &[], "lens pizza", 12, &settings);
        assert!(lens
            .items
            .iter()
            .any(|i| i.source == OmniboxSuggestionSource::Lens));
    }

    #[test]
    fn w16_sync_history_depth() {
        assert_eq!(omnibox_sync_history_depth(), 512);
    }
}
