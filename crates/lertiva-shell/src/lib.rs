//! Tab and omnibox state (UI-agnostic; Tauri/egui bind in Faz 2+).

use lertiva_core::perf_budget::MAX_TABS_DEFAULT;
use lertiva_net::{parse_url, Scheme, Url};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tab {
    pub id: u32,
    pub url: Url,
    pub title: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShellState {
    pub tabs: Vec<Tab>,
    pub active_tab_id: u32,
    next_id: u32,
}

impl Default for ShellState {
    fn default() -> Self {
        let tab = Tab {
            id: 1,
            url: parse_url("https://example.com/").expect("static url"),
            title: "Example".into(),
        };
        Self {
            tabs: vec![tab],
            active_tab_id: 1,
            next_id: 2,
        }
    }
}

impl ShellState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == self.active_tab_id)
    }

    pub fn new_tab(&mut self, raw_url: &str) -> Result<u32, ShellError> {
        if self.tabs.len() >= MAX_TABS_DEFAULT {
            return Err(ShellError::TabLimitReached);
        }
        let url = normalize_navigation_url(raw_url)?;
        let id = self.next_id;
        self.next_id += 1;
        let title = url.host.clone();
        self.tabs.push(Tab { id, url, title });
        self.active_tab_id = id;
        Ok(id)
    }

    pub fn navigate_active(&mut self, raw_url: &str) -> Result<(), ShellError> {
        let url = normalize_navigation_url(raw_url)?;
        policy_check_top_level(&url)?;
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == self.active_tab_id)
            .ok_or(ShellError::NoActiveTab)?;
        tab.title = url.host.clone();
        tab.url = url;
        Ok(())
    }
}

/// User omnibox input → navigable HTTPS URL.
pub fn normalize_navigation_url(raw: &str) -> Result<Url, ShellError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ShellError::EmptyUrl);
    }
    let with_scheme = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let normalized = if with_scheme
        .split_once("://")
        .is_some_and(|(_, rest)| !rest.is_empty() && !rest.contains('/'))
    {
        format!("{with_scheme}/")
    } else {
        with_scheme
    };
    Ok(parse_url(&normalized)?)
}

/// Strict MVP: block top-level `http://` navigations.
fn policy_check_top_level(url: &Url) -> Result<(), ShellError> {
    if url.scheme == Scheme::Http {
        return Err(ShellError::InsecureNavigationBlocked);
    }
    Ok(())
}

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum ShellError {
    #[error("empty URL")]
    EmptyUrl,
    #[error("no active tab")]
    NoActiveTab,
    #[error("insecure top-level navigation blocked in strict mode")]
    InsecureNavigationBlocked,
    #[error("maximum tab count reached")]
    TabLimitReached,
    #[error(transparent)]
    Net(#[from] lertiva_net::ParseError),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_open_example_com() {
        let mut shell = ShellState::new();
        shell.navigate_active("example.com").unwrap();
        let tab = shell.active_tab().unwrap();
        assert_eq!(tab.url.host, "example.com");
        assert_eq!(tab.url.to_string(), "https://example.com/");
    }

    #[test]
    fn normalizes_bare_host() {
        let u = normalize_navigation_url("example.org").unwrap();
        assert!(u.to_string().starts_with("https://"));
    }
}
