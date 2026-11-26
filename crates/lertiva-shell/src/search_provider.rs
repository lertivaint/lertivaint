//! Anlaşmalı arama dağıtımı — Bing öncelikli URL şablonları (E7 / ADR-470).

use crate::shell_settings::{SearchEngine, ShellSettings};
use crate::{normalize_navigation_url, ShellError};
use lertiva_net::Url;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// CI / verify script stamp.
pub const SEARCH_PROVIDER_BING_PIPELINE_CONTRACT: &str = "search-provider-bing-pipeline-v1";

/// Ortam: Microsoft partner `PC=` kodu (production secret; repoda değer yok).
pub const ENV_BING_PARTNER_PC: &str = "LERTIVAINT_BING_PC";

/// Gelir sayımı kapalı kanallar (BETA unsigned vb.).
pub const ENV_SEARCH_REVENUE_ENABLED: &str = "LERTIVAINT_SEARCH_REVENUE_ENABLED";

pub const SEARCH_PROVIDER_REVENUE_CONTRACT: &str = "search-provider-revenue-mode-v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchRevenueMode {
    /// Sayaç var; `revenue_eligible` her zaman false.
    Off,
    /// Gelir env açık / PC eksik — uyarı log; sayaç işaretsiz.
    Staging,
    /// Bing + gerçek `LERTIVAINT_BING_PC` + gelir kapısı açık.
    Live,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct SearchProviderStatus {
    pub contract: String,
    pub provider: String,
    pub revenue_mode: SearchRevenueMode,
    pub pc_configured: bool,
    pub revenue_eligible: bool,
    pub dispatch_count: u64,
    pub release_channel: String,
}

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
static STAGING_PC_WARNED: AtomicBool = AtomicBool::new(false);

pub fn search_dispatch_count() -> u64 {
    SEARCH_DISPATCH_COUNT.load(Ordering::Relaxed)
}

fn search_engine_provider_id(engine: SearchEngine) -> &'static str {
    match engine {
        SearchEngine::Bing => "bing",
        SearchEngine::DuckDuckGo => "duck_duck_go",
        SearchEngine::DefaultHost => "default_host",
    }
}

fn search_revenue_env_explicit() -> Option<bool> {
    match std::env::var(ENV_SEARCH_REVENUE_ENABLED).as_deref() {
        Ok("1") | Ok("true") | Ok("yes") => Some(true),
        Ok("0") | Ok("false") | Ok("no") => Some(false),
        _ => None,
    }
}

/// F2b — canlı gelir yalnızca `Live`; staging ortamı sahte PC üretmez.
pub fn evaluate_search_revenue_mode() -> SearchRevenueMode {
    let pc = bing_partner_pc_from_env();
    match (search_revenue_env_explicit(), pc) {
        (Some(false), _) => SearchRevenueMode::Off,
        (Some(true), Some(_)) => SearchRevenueMode::Live,
        (Some(true), None) => SearchRevenueMode::Staging,
        (None, Some(_)) => SearchRevenueMode::Live,
        (None, None) => SearchRevenueMode::Off,
    }
}

pub fn evaluate_search_provider_status(settings: &ShellSettings) -> SearchProviderStatus {
    let mode = evaluate_search_revenue_mode();
    let pc_configured = bing_partner_pc_from_env().is_some();
    let revenue_eligible =
        settings.search_engine == SearchEngine::Bing && mode == SearchRevenueMode::Live;
    SearchProviderStatus {
        contract: SEARCH_PROVIDER_REVENUE_CONTRACT.into(),
        provider: search_engine_provider_id(settings.search_engine).into(),
        revenue_mode: mode,
        pc_configured,
        revenue_eligible,
        dispatch_count: search_dispatch_count(),
        release_channel: lertiva_core::distribution::release_channel(),
    }
}

/// Mutabakat telemetrisi için sayaç (v1: bellek; v2: persist). Sorgu metni saklanmaz.
pub fn record_search_dispatch(
    engine: SearchEngine,
    surface: SearchDispatchSurface,
    revenue_eligible: bool,
) {
    let _ = (engine, surface, revenue_eligible);
    if engine == SearchEngine::Bing && evaluate_search_revenue_mode() == SearchRevenueMode::Staging
        && !STAGING_PC_WARNED.swap(true, Ordering::Relaxed)
    {
        eprintln!(
            "[search-provider] revenue staging: {} set without {}",
            ENV_SEARCH_REVENUE_ENABLED,
            ENV_BING_PARTNER_PC
        );
    }
    SEARCH_DISPATCH_COUNT.fetch_add(1, Ordering::Relaxed);
    crate::search_dispatch_metrics::record_dispatch_event(engine, surface, revenue_eligible);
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
    matches!(evaluate_search_revenue_mode(), SearchRevenueMode::Live)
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

    #[test]
    fn revenue_mode_live_requires_pc_when_env_on() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::remove_var(ENV_BING_PARTNER_PC);
            std::env::set_var(ENV_SEARCH_REVENUE_ENABLED, "1");
        }
        assert_eq!(evaluate_search_revenue_mode(), SearchRevenueMode::Staging);
        unsafe {
            std::env::set_var(ENV_BING_PARTNER_PC, "TESTPC");
        }
        assert_eq!(evaluate_search_revenue_mode(), SearchRevenueMode::Live);
        unsafe {
            std::env::remove_var(ENV_BING_PARTNER_PC);
            std::env::remove_var(ENV_SEARCH_REVENUE_ENABLED);
        }
    }

    #[test]
    fn revenue_mode_off_when_explicit_disabled() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var(ENV_BING_PARTNER_PC, "TESTPC");
            std::env::set_var(ENV_SEARCH_REVENUE_ENABLED, "0");
        }
        assert_eq!(evaluate_search_revenue_mode(), SearchRevenueMode::Off);
        unsafe {
            std::env::remove_var(ENV_BING_PARTNER_PC);
            std::env::remove_var(ENV_SEARCH_REVENUE_ENABLED);
        }
    }
}