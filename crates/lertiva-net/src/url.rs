use std::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Url {
    pub scheme: Scheme,
    pub host: String,
    pub path: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Scheme {
    Http,
    Https,
}

impl fmt::Display for Url {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self.scheme {
            Scheme::Http => "http",
            Scheme::Https => "https",
        };
        write!(f, "{s}://{}{}", self.host, self.path)
    }
}

/// Parses a minimal subset for tests; full WHATWG parser later.
pub fn parse_url(input: &str) -> Result<Url, ParseError> {
    let rest = input
        .strip_prefix("https://")
        .map(|r| (Scheme::Https, r))
        .or_else(|| input.strip_prefix("http://").map(|r| (Scheme::Http, r)))
        .ok_or(ParseError::MissingScheme)?;

    let (host, path) = match rest.1.split_once('/') {
        Some((h, p)) => (h.to_string(), format!("/{p}")),
        None => (rest.1.to_string(), "/".into()),
    };

    if host.is_empty() {
        return Err(ParseError::EmptyHost);
    }

    Ok(Url {
        scheme: rest.0,
        host,
        path,
    })
}

/// Ürün site izinleri sayfası — yerel `permissions.html`.
pub fn is_product_permissions_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("permissions.lertivaint")
        || lower.starts_with("chrome://settings/content")
        || lower.starts_with("chrome://site-settings")
    {
        return true;
    }
    parse_url(trimmed)
        .ok()
        .is_some_and(|u| u.host.eq_ignore_ascii_case("permissions.lertivaint"))
}

/// Ürün geçmiş sayfası — yerel `history.html` (Chrome `chrome://history` benzeri).
pub fn is_product_history_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("history.lertivaint") || lower.starts_with("chrome://history") {
        return true;
    }
    parse_url(trimmed)
        .ok()
        .is_some_and(|u| u.host.eq_ignore_ascii_case("history.lertivaint"))
}

/// CPF-3 akıcılık diagnostik — yerel `fluidity.html` (Chrome `chrome://fluidity` benzeri).
pub fn is_product_fluidity_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("fluidity.lertivaint") || lower.starts_with("chrome://fluidity") {
        return true;
    }
    parse_url(trimmed)
        .ok()
        .is_some_and(|u| u.host.eq_ignore_ascii_case("fluidity.lertivaint"))
}

/// Ürün indirmeler sayfası — yerel `downloads.html` (Chrome `chrome://downloads` benzeri).
pub fn is_product_downloads_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("downloads.lertivaint") || lower.starts_with("chrome://downloads") {
        return true;
    }
    parse_url(trimmed)
        .ok()
        .is_some_and(|u| u.host.eq_ignore_ascii_case("downloads.lertivaint"))
}

/// Kabuk iframe sayfaları (CEF atlanır).
pub fn is_shell_embedded_page_url(raw: &str) -> bool {
    is_product_newtab_url(raw)
        || is_product_downloads_url(raw)
        || is_product_history_url(raw)
        || is_product_permissions_url(raw)
        || is_product_fluidity_url(raw)
}

/// Ürün yeni sekme URL’si — gerçek ağ yok; masaüstü kabuk yerel `start.html` gösterir.
pub fn is_product_newtab_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower == "about:newtab" || lower.contains("newtab.lertivaint") {
        return true;
    }
    parse_url(trimmed)
        .ok()
        .is_some_and(|u| u.host.eq_ignore_ascii_case("newtab.lertivaint"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_https_root() {
        let u = parse_url("https://example.com/").unwrap();
        assert_eq!(u.host, "example.com");
        assert_eq!(u.scheme, Scheme::Https);
    }

    #[test]
    fn product_newtab_url_detection() {
        assert!(is_product_newtab_url("https://newtab.lertivaint/"));
        assert!(is_product_newtab_url("about:newtab"));
        assert!(!is_product_newtab_url("https://example.com/"));
    }

    #[test]
    fn product_downloads_url_detection() {
        assert!(is_product_downloads_url("https://downloads.lertivaint/"));
        assert!(is_product_downloads_url("chrome://downloads"));
        assert!(is_shell_embedded_page_url("https://downloads.lertivaint/"));
        assert!(!is_product_downloads_url("https://example.com/"));
    }

    #[test]
    fn product_history_url_detection() {
        assert!(is_product_history_url("https://history.lertivaint/"));
        assert!(is_product_history_url("chrome://history"));
        assert!(is_shell_embedded_page_url("https://history.lertivaint/"));
        assert!(!is_product_history_url("https://example.com/"));
    }

    #[test]
    fn product_fluidity_url_detection() {
        assert!(is_product_fluidity_url("https://fluidity.lertivaint/"));
        assert!(is_product_fluidity_url("chrome://fluidity"));
        assert!(is_product_fluidity_url(
            "https://fluidity.lertivaint/?pane=runtime"
        ));
        assert!(is_shell_embedded_page_url("https://fluidity.lertivaint/"));
        assert!(!is_product_fluidity_url("https://example.com/"));
    }

    #[test]
    fn product_permissions_url_detection() {
        assert!(is_product_permissions_url(
            "https://permissions.lertivaint/"
        ));
        assert!(is_product_permissions_url("chrome://settings/content"));
        assert!(is_shell_embedded_page_url(
            "https://permissions.lertivaint/"
        ));
        assert!(!is_product_permissions_url("https://example.com/"));
    }

    #[test]
    fn rejects_missing_scheme() {
        assert_eq!(
            parse_url("example.com").unwrap_err(),
            ParseError::MissingScheme
        );
    }
}

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum ParseError {
    #[error("URL must start with http:// or https://")]
    MissingScheme,
    #[error("host is empty")]
    EmptyHost,
}
