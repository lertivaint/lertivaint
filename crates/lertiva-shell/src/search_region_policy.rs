//! ADR-470 F6 — bölgeye göre arama motoru kataloğu (AB choice öncesi katalog).

use crate::search_dispatch_metrics::region_iso_for_metrics;
use crate::shell_settings::SearchEngine;

pub const SEARCH_REGION_POLICY_CONTRACT: &str = "search-region-policy-v1";

/// AB üye ISO kodları (F6.2 choice screen öncesi Bing varsayılanı kapalı).
const EU_ISO: &[&str] = &[
    "AT", "BE", "BG", "HR", "CY", "CZ", "DK", "EE", "FI", "FR", "DE", "GR", "HU", "IE", "IT", "LV",
    "LT", "LU", "MT", "NL", "PL", "PT", "RO", "SK", "SI", "ES", "SE",
];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchRegionPolicy {
    pub region_iso: String,
    pub default_engine: SearchEngine,
    pub allowed_engines: Vec<SearchEngine>,
    pub bing_default_permitted: bool,
}

fn region_bucket(iso: &str) -> &'static str {
    let u = iso.trim().to_ascii_uppercase();
    if u == "TR" {
        return "TR";
    }
    if u == "US" {
        return "US";
    }
    if EU_ISO.iter().any(|c| *c == u) {
        return "EU";
    }
    "ROW"
}

/// Kanal varsayılanına bölge kısıtı uygular (F6.3).
pub fn effective_default_search_engine(channel_default: SearchEngine) -> SearchEngine {
    let policy = search_region_policy_from_env();
    if channel_default == SearchEngine::Bing && !policy.bing_default_permitted {
        SearchEngine::DuckDuckGo
    } else {
        channel_default
    }
}

pub fn search_region_policy_from_env() -> SearchRegionPolicy {
    let region_iso = region_iso_for_metrics();
    policy_for_iso(&region_iso)
}

pub fn policy_for_iso(region_iso: &str) -> SearchRegionPolicy {
    match region_bucket(region_iso) {
        "TR" => SearchRegionPolicy {
            region_iso: region_iso.to_ascii_uppercase(),
            default_engine: SearchEngine::Bing,
            allowed_engines: vec![
                SearchEngine::Bing,
                SearchEngine::DuckDuckGo,
                SearchEngine::DefaultHost,
            ],
            bing_default_permitted: true,
        },
        "US" => SearchRegionPolicy {
            region_iso: region_iso.to_ascii_uppercase(),
            default_engine: SearchEngine::Bing,
            allowed_engines: vec![
                SearchEngine::Bing,
                SearchEngine::DuckDuckGo,
                SearchEngine::DefaultHost,
            ],
            bing_default_permitted: true,
        },
        "EU" => SearchRegionPolicy {
            region_iso: region_iso.to_ascii_uppercase(),
            default_engine: SearchEngine::DuckDuckGo,
            allowed_engines: vec![
                SearchEngine::DuckDuckGo,
                SearchEngine::Bing,
                SearchEngine::DefaultHost,
            ],
            bing_default_permitted: false,
        },
        _ => SearchRegionPolicy {
            region_iso: region_iso.to_ascii_uppercase(),
            default_engine: SearchEngine::DuckDuckGo,
            allowed_engines: vec![
                SearchEngine::DuckDuckGo,
                SearchEngine::Bing,
                SearchEngine::DefaultHost,
            ],
            bing_default_permitted: false,
        },
    }
}

pub fn is_eu_jurisdiction(region_iso: &str) -> bool {
    region_bucket(region_iso) == "EU"
}

pub fn search_engine_allowed_in_region(engine: SearchEngine, region_iso: &str) -> bool {
    policy_for_iso(region_iso).allowed_engines.contains(&engine)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn f63_eu_blocks_bing_default_on_stable_channel() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe { std::env::set_var("LERTIVAINT_REGION_ISO", "DE") };
        let policy = policy_for_iso("DE");
        assert!(!policy.bing_default_permitted);
        assert_eq!(
            effective_default_search_engine(SearchEngine::Bing),
            SearchEngine::DuckDuckGo
        );
        unsafe { std::env::remove_var("LERTIVAINT_REGION_ISO") };
    }

    #[test]
    fn f63_tr_allows_bing_default() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe { std::env::set_var("LERTIVAINT_REGION_ISO", "TR") };
        let policy = policy_for_iso("TR");
        assert!(policy.bing_default_permitted);
        assert_eq!(
            effective_default_search_engine(SearchEngine::Bing),
            SearchEngine::Bing
        );
        unsafe { std::env::remove_var("LERTIVAINT_REGION_ISO") };
    }

    #[test]
    fn f61_region_iso_from_env() {
        let _guard = ENV_LOCK.lock().unwrap();
        unsafe { std::env::set_var("LERTIVAINT_REGION_ISO", "TR") };
        let policy = search_region_policy_from_env();
        assert_eq!(policy.region_iso, "TR");
        assert!(policy.bing_default_permitted);
        unsafe { std::env::remove_var("LERTIVAINT_REGION_ISO") };
    }
}
