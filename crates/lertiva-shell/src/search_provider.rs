//! Anlaşmalı arama dağıtımı — Bing öncelikli URL şablonları (E7 / ADR-470).

use crate::shell_settings::SearchEngine;
use crate::{normalize_navigation_url, ShellError};
use lertiva_net::Url;
use std::sync::atomic::{AtomicU64, Ordering};

/// CI / verify script stamp.
pub const SEARCH_PROVIDER_BING_PIPELINE_CONTRACT: &str = "search-provider-bing-pipeline-v1";

/// Ortam: Microsoft partner `PC=` kodu (production secret; repoda değer yok).
pub const ENV_BING_PARTNER_PC: &str = "LERTIVAINT_BING_PC";

/// Gelir sayımı kapalı kanallar (BETA unsigned vb.).
pub const ENV_SEARCH_REVENUE_ENABLED: &str = "LERTIVAINT_SEARCH_REVENUE_ENABLED";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SearchDispatchSurface {
    Omnibox,
    NewTab,
    Suggestion,
}

pub fn search_dispatch_surface_from_str(raw: &str) -> SearchDispatchSurface {
    match raw.trim().to_ascii_lowercase().as_str() {
        "new_tab" | "newtab" | "ntp" => SearchDispatchSurface::NewTab,
        "suggestion" | "suggestions" => SearchDispatchSurface::Suggestion,
        _ => SearchDispatchSurface::Omnibox,
    }
}

static SEARCH_DISPATCH_COUNT: AtomicU64 = AtomicU64::new(0);

/// Mutabakat telemetrisi için sayaç (v1: bellek; v2: persist). Sorgu metni saklanmaz.
pub fn record_search_dispatch(
    engine: SearchEngine,
    surface: SearchDispatchSurface,
    revenue_eligible: bool,
) {
    let _ = (engine, surface, revenue_eligible);
    SEARCH_DISPATCH_COUNT.fetch_add(1, Ordering::Relaxed);
}

#[cfg(test)]
pub fn search_dispatch_count_for_tests() -> u64 {
    SEARCH_DISPATCH_COUNT.load(Ordering::Relaxed)
}

#[cfg(test)]
pub fn reset_search_dispatch_count_for_tests() {
    SEARCH_DISPATCH_COUNT.store(0, Ordering::Relaxed);
}

pub fn bing_partner_pc_from_env() -> Option<String> {
    std::env::var(ENV_BING_PARTNER_PC)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn search_revenue_enabled_from_env() -> bool {
    match std::env::var(ENV_SEARCH_REVENUE_ENABLED).as_deref() {
        Ok("1") | Ok("true") | Ok("yes") => true,
        Ok("0") | Ok("false") | Ok("no") => false,
        _ => bing_partner_pc_from_env().is_some(),
    }
}

fn percent_encode_query(q: &str) -> String {
    let mut out = String::with_capacity(q.len());
    for b in q.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn percent_encode_token(token: &str) -> String {
    let mut out = String::with_capacity(token.len());
    for b in token.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Arama sorgusu → HTTPS sonuç URL (omnibox / NTP ortak).
pub fn build_search_url(engine: SearchEngine, raw_query: &str) -> Result<Url, ShellError> {
    build_search_url_for_surface(engine, raw_query, SearchDispatchSurface::Omnibox)
}

/// Yüzeye göre Bing `FORM=` (NTP vs omnibox) ve ortak DDG şablonu.
pub fn build_search_url_for_surface(
    engine: SearchEngine,
    raw_query: &str,
    surface: SearchDispatchSurface,
) -> Result<Url, ShellError> {
    let trimmed = raw_query.trim();
    if trimmed.is_empty() {
        return Err(ShellError::EmptyUrl);
    }
    let q = percent_encode_query(trimmed);
    let url = match engine {
        SearchEngine::DuckDuckGo => format!("https://duckduckgo.com/?q={q}"),
        SearchEngine::Bing => {
            let mut u = format!("https://www.bing.com/search?q={q}");
            if let Some(pc) = bing_partner_pc_from_env() {
                u.push_str("&PC=");
                u.push_str(&percent_encode_token(&pc));
            } else {
                let form = match surface {
                    SearchDispatchSurface::NewTab => "LERTIVAINT_NTP",
                    _ => "LERTIVAINT",
                };
                u.push_str("&FORM=");
                u.push_str(form);
            }
            u
        }
        SearchEngine::DefaultHost => {
            return normalize_navigation_url(trimmed);
        }
    };
    normalize_navigation_url(&url)
}

pub fn resolve_search_revenue_eligible(engine: SearchEngine) -> bool {
    search_revenue_enabled_from_env() && engine == SearchEngine::Bing
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn bing_search_url_includes_partner_pc_when_env_set() {
        let _guard = ENV_LOCK.lock().unwrap();
        // SAFETY: test-only single-threaded lock
        unsafe { std::env::set_var(ENV_BING_PARTNER_PC, "TESTPC") };
        let u = build_search_url(SearchEngine::Bing, "rust browser").unwrap();
        let s = u.to_string();
        assert!(s.contains("bing.com/search"));
        assert!(s.contains("q=rust+browser"));
        assert!(s.contains("PC=TESTPC"));
        unsafe { std::env::remove_var(ENV_BING_PARTNER_PC) };
    }

    #[test]
    fn bing_search_url_falls_back_form_without_partner() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe { std::env::remove_var(ENV_BING_PARTNER_PC) };
        let u = build_search_url(SearchEngine::Bing, "lertiva").unwrap();
        assert!(u.to_string().contains("FORM=LERTIVAINT"));
    }

    #[test]
    fn bing_ntp_surface_uses_ntp_form() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe { std::env::remove_var(ENV_BING_PARTNER_PC) };
        let u = build_search_url_for_surface(
            SearchEngine::Bing,
            "lertiva",
            SearchDispatchSurface::NewTab,
        )
        .unwrap();
        assert!(u.to_string().contains("FORM=LERTIVAINT_NTP"));
    }

    #[test]
    fn ddg_unchanged() {
        let u = build_search_url(SearchEngine::DuckDuckGo, "a b").unwrap();
        assert!(u.to_string().contains("duckduckgo.com"));
    }

    #[test]
    fn dispatch_counter_increments() {
        reset_search_dispatch_count_for_tests();
        record_search_dispatch(
            SearchEngine::Bing,
            SearchDispatchSurface::Omnibox,
            true,
        );
        assert_eq!(search_dispatch_count_for_tests(), 1);
    }
}