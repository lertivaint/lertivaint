//! S14 — per-origin site permission overrides (Chrome settings subset).

use crate::ShellError;
use lertiva_net::parse_url;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SitePermissionKind {
    Cookies,
    Javascript,
    Notifications,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SitePermissionDecision {
    Default,
    Allow,
    Block,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SitePermissionEntry {
    pub origin: String,
    pub kind: SitePermissionKind,
    pub decision: SitePermissionDecision,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct SitePermissionRow {
    pub kind: SitePermissionKind,
    pub decision: SitePermissionDecision,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct SitePermissionsPanelStatus {
    pub active_origin: Option<String>,
    pub rows: Vec<SitePermissionRow>,
    pub override_count: usize,
}

#[derive(Clone, Debug, Default)]
pub struct SitePermissionsStore {
    pub entries: Vec<SitePermissionEntry>,
}

/// Chrome-parity izin türü sayısı (CPF-5R-3 güvenlik paneli).
pub const SITE_PERMISSION_KIND_COUNT: usize = 3;

const ALL_KINDS: [SitePermissionKind; 3] = [
    SitePermissionKind::Cookies,
    SitePermissionKind::Javascript,
    SitePermissionKind::Notifications,
];

pub fn normalize_origin(origin: &str) -> Result<String, ShellError> {
    if let Some(o) = origin_from_url(origin) {
        return Ok(o);
    }
    let with_slash = if origin.contains("://") {
        origin.to_string()
    } else {
        return Err(ShellError::InvalidSiteOrigin);
    };
    origin_from_url(&with_slash).ok_or(ShellError::InvalidSiteOrigin)
}

pub fn origin_from_url(raw: &str) -> Option<String> {
    let u = parse_url(raw).ok()?;
    let scheme = match u.scheme {
        lertiva_net::Scheme::Http => "http",
        lertiva_net::Scheme::Https => "https",
    };
    Some(format!("{scheme}://{}", u.host))
}

/// S14 katalog kapısı — her origin için üç izin satırı.
pub fn site_permission_catalog_ready() -> bool {
    ALL_KINDS.len() == SITE_PERMISSION_KIND_COUNT
        && ALL_KINDS.contains(&SitePermissionKind::Cookies)
        && ALL_KINDS.contains(&SitePermissionKind::Javascript)
        && ALL_KINDS.contains(&SitePermissionKind::Notifications)
}

impl SitePermissionsStore {
    pub fn decision(&self, origin: &str, kind: SitePermissionKind) -> SitePermissionDecision {
        self.entries
            .iter()
            .find(|e| e.origin == origin && e.kind == kind)
            .map(|e| e.decision)
            .unwrap_or(SitePermissionDecision::Default)
    }

    pub fn set(
        &mut self,
        origin: &str,
        kind: SitePermissionKind,
        decision: SitePermissionDecision,
    ) -> Result<(), ShellError> {
        let normalized = normalize_origin(origin)?;
        if let Some(row) = self
            .entries
            .iter_mut()
            .find(|e| e.origin == normalized && e.kind == kind)
        {
            row.decision = decision;
            if decision == SitePermissionDecision::Default {
                self.entries
                    .retain(|e| !(e.origin == normalized && e.kind == kind));
            }
            return Ok(());
        }
        if decision == SitePermissionDecision::Default {
            return Ok(());
        }
        self.entries.push(SitePermissionEntry {
            origin: normalized,
            kind,
            decision,
        });
        Ok(())
    }

    pub fn panel_for_origin(&self, active_origin: Option<&str>) -> SitePermissionsPanelStatus {
        let rows = if let Some(origin) = active_origin {
            ALL_KINDS
                .iter()
                .map(|kind| SitePermissionRow {
                    kind: *kind,
                    decision: self.decision(origin, *kind),
                })
                .collect()
        } else {
            Vec::new()
        };
        SitePermissionsPanelStatus {
            active_origin: active_origin.map(String::from),
            rows,
            override_count: self.entries.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s14_origin_and_permission_roundtrip() {
        assert_eq!(
            origin_from_url("https://news.example/path").as_deref(),
            Some("https://news.example")
        );
        let mut store = SitePermissionsStore::default();
        store
            .set(
                "https://news.example",
                SitePermissionKind::Cookies,
                SitePermissionDecision::Block,
            )
            .unwrap();
        assert_eq!(
            store.decision("https://news.example", SitePermissionKind::Cookies),
            SitePermissionDecision::Block
        );
        let panel = store.panel_for_origin(Some("https://news.example"));
        assert_eq!(panel.rows.len(), 3);
        assert_eq!(panel.override_count, 1);
    }

    #[test]
    fn cpf5r3_permission_catalog_has_three_kinds() {
        assert!(super::site_permission_catalog_ready());
    }
}
