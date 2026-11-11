//! `lertiva://` handler URLs (Faz 4).

use crate::capability::BridgeCapability;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Parsed `lertiva://<product><path>[?query]`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LertivaUrl {
    pub product: BridgeCapability,
    pub path: String,
    pub query: Option<String>,
}

impl fmt::Display for LertivaUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let product = product_scheme_name(self.product);
        write!(f, "lertiva://{product}{}", self.path)?;
        if let Some(q) = &self.query {
            write!(f, "?{q}")?;
        }
        Ok(())
    }
}

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum LertivaParseError {
    #[error("expected lertiva:// scheme")]
    BadScheme,
    #[error("empty product host")]
    EmptyProduct,
    #[error("unknown lertiva product: {0}")]
    UnknownProduct(String),
}

pub fn product_scheme_name(cap: BridgeCapability) -> &'static str {
    match cap {
        BridgeCapability::ZipPreview => "zip",
        BridgeCapability::ArcBookmarks => "arc",
        BridgeCapability::PageEditor => "page",
    }
}

pub fn parse_lertiva_url(raw: &str) -> Result<LertivaUrl, LertivaParseError> {
    let trimmed = raw.trim();
    let rest = trimmed
        .strip_prefix("lertiva://")
        .ok_or(LertivaParseError::BadScheme)?;
    let (authority_path, query) = match rest.split_once('?') {
        Some((a, q)) => (a, Some(q.to_string())),
        None => (rest, None),
    };
    let (host, path) = match authority_path.split_once('/') {
        Some((h, p)) => (h, format!("/{p}")),
        None if authority_path.is_empty() => return Err(LertivaParseError::EmptyProduct),
        None => (authority_path, "/".into()),
    };
    if host.is_empty() {
        return Err(LertivaParseError::EmptyProduct);
    }
    let product = match host.to_ascii_lowercase().as_str() {
        "zip" => BridgeCapability::ZipPreview,
        "arc" => BridgeCapability::ArcBookmarks,
        "page" => BridgeCapability::PageEditor,
        other => return Err(LertivaParseError::UnknownProduct(other.to_string())),
    };
    Ok(LertivaUrl {
        product,
        path,
        query,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_zip_preview() {
        let u = parse_lertiva_url("lertiva://zip/preview/archive.zip").unwrap();
        assert_eq!(u.product, BridgeCapability::ZipPreview);
        assert_eq!(u.path, "/preview/archive.zip");
    }

    #[test]
    fn parses_arc_with_query() {
        let u = parse_lertiva_url("lertiva://arc/graph?depth=2").unwrap();
        assert_eq!(u.product, BridgeCapability::ArcBookmarks);
        assert_eq!(u.query.as_deref(), Some("depth=2"));
    }
}
