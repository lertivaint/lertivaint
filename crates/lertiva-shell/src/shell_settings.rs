//! S16 (P1) — kabuk ayarları (ana sayfa, arama, yer imi çubuğu).

use crate::{normalize_navigation_url, ShellError};
use lertiva_net::Url;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchEngine {
    /// Omnibox’ta nokta içeren girdiler `https://…` (mevcut davranış).
    DefaultHost,
    DuckDuckGo,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellSettings {
    pub homepage_url: String,
    pub search_engine: SearchEngine,
    pub bookmark_bar_visible: bool,
}

impl Default for ShellSettings {
    fn default() -> Self {
        Self {
            homepage_url: "https://example.com/".into(),
            search_engine: SearchEngine::DefaultHost,
            bookmark_bar_visible: true,
        }
    }
}

impl ShellSettings {
    pub fn validate(&self) -> Result<(), ShellError> {
        if self.homepage_url.trim().is_empty() {
            return Err(ShellError::InvalidHomepageUrl);
        }
        let _ = normalize_navigation_url(&self.homepage_url)?;
        Ok(())
    }
}

fn looks_like_url(raw: &str) -> bool {
    let t = raw.trim();
    if t.is_empty() {
        return false;
    }
    if t.contains("://") || t.starts_with("lertiva://") {
        return true;
    }
    !t.contains(' ') && !t.contains('\t') && t.contains('.')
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

/// Omnibox / yeni sekme girdisi → URL (ayarlı arama motoru).
pub fn resolve_omnibox_input(settings: &ShellSettings, raw: &str) -> Result<Url, ShellError> {
    settings.validate()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return normalize_navigation_url(&settings.homepage_url);
    }
    if looks_like_url(trimmed) {
        return normalize_navigation_url(trimmed);
    }
    if settings.search_engine == SearchEngine::DuckDuckGo {
        let q = percent_encode_query(trimmed);
        return normalize_navigation_url(&format!("https://duckduckgo.com/?q={q}"));
    }
    normalize_navigation_url(trimmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s16_search_query_routes_to_ddg() {
        let settings = ShellSettings {
            search_engine: SearchEngine::DuckDuckGo,
            ..Default::default()
        };
        let u = resolve_omnibox_input(&settings, "rust browser").unwrap();
        assert!(u.to_string().contains("duckduckgo.com"));
        assert!(u.to_string().contains("rust+browser"));
    }

    #[test]
    fn s16_empty_uses_homepage() {
        let settings = ShellSettings {
            homepage_url: "https://home.test/".into(),
            ..Default::default()
        };
        let u = resolve_omnibox_input(&settings, "").unwrap();
        assert!(u.to_string().contains("home.test"));
    }
}
