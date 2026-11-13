//! UD2.5 — mock belge başlığı (gerçek CEF `OnTitleChange` yerine).

use lertiva_net::Url;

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
}
