//! UD2.5 — belge başlığı (mock motor; CEF shim `OnTitleChange`).

use lertiva_net::Url;

/// Renderer navigation title: CEF gerçek başlık, yoksa URL heuristic.
pub fn document_title_for_navigation(url: &Url, cef_title: Option<&str>) -> String {
    if let Some(t) = cef_title {
        let trimmed = t.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    mock_document_title(url)
}

pub fn mock_document_title(url: &Url) -> String {
    match url.host.as_str() {
        "example.com" | "www.example.com" => "Example Domain".into(),
        "example.org" | "www.example.org" => "Example Organization".into(),
        other if other.ends_with(".example") => format!("IANA — {other}"),
        _ => {
            let trimmed = url.path.trim_matches('/');
            if trimmed.is_empty() {
                url.host.clone()
            } else {
                format!("{} — {}", url.host, trimmed)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lertiva_net::parse_url;

    #[test]
    fn ud25_example_com_title() {
        let u = parse_url("https://example.com/").unwrap();
        assert_eq!(mock_document_title(&u), "Example Domain");
    }

    #[test]
    fn ud25_cef_title_preferred() {
        let u = parse_url("https://example.com/").unwrap();
        assert_eq!(
            document_title_for_navigation(&u, Some("IANA — example.com")),
            "IANA — example.com"
        );
        assert_eq!(
            document_title_for_navigation(&u, Some("  ")),
            "Example Domain"
        );
    }
}
