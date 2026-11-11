use crate::guard;
use lertiva_bridge::{parse_lertiva_url, LertivaIntegration, LertivaRequest};
use lertiva_integration_arc::ArcIntegration;
use lertiva_integration_page::PageIntegration;
use lertiva_integration_zip::ZipIntegration;

pub fn handle(url: &str, method: &str) -> (u16, String) {
    if method != "GET" {
        return (405, r#"{"error":"method not allowed"}"#.into());
    }
    if !guard::url_allowed(url) {
        return (414, r#"{"error":"uri too long"}"#.into());
    }
    let path = url.split('?').next().unwrap_or(url);
    match path {
        "/health" => (200, r#"{"ok":true}"#.into()),
        "/v1/preview" => zip_preview(query_param(url, "archive")),
        "/v1/graph" => arc_preview(query_param(url, "route")),
        "/v1/doc" => page_preview(query_param(url, "doc")),
        _ => (404, format!(r#"{{"error":"not found","path":"{path}"}}"#)),
    }
}

fn query_param(url: &str, key: &str) -> Option<String> {
    let q = url.split('?').nth(1)?;
    for part in q.split('&') {
        let mut kv = part.splitn(2, '=');
        if kv.next()? == key {
            return kv.next().map(|v| v.to_string());
        }
    }
    None
}

fn zip_preview(archive: Option<String>) -> (u16, String) {
    let Some(archive) = archive else {
        return (400, r#"{"error":"missing archive"}"#.into());
    };
    if !guard::safe_query_value(&archive) {
        return (400, r#"{"error":"invalid archive"}"#.into());
    }
    let raw = format!("lertiva://zip/preview/{archive}");
    let Ok(parsed) = parse_lertiva_url(&raw) else {
        return (400, r#"{"error":"bad archive"}"#.into());
    };
    match ZipIntegration.handle(&LertivaRequest { url: parsed }) {
        Ok(r) => (200, r.preview_json),
        Err(e) => (500, format!(r#"{{"error":"{e}"}}"#)),
    }
}

fn arc_preview(route: Option<String>) -> (u16, String) {
    let route = route.unwrap_or_else(|| "graph".into());
    if !guard::safe_query_value(&route) {
        return (400, r#"{"error":"invalid route"}"#.into());
    }
    let raw = format!("lertiva://arc/{route}");
    let Ok(parsed) = parse_lertiva_url(&raw) else {
        return (400, r#"{"error":"bad route"}"#.into());
    };
    match ArcIntegration.handle(&LertivaRequest { url: parsed }) {
        Ok(r) => (200, r.preview_json),
        Err(e) => (500, format!(r#"{{"error":"{e}"}}"#)),
    }
}

fn page_preview(doc: Option<String>) -> (u16, String) {
    let doc = doc.unwrap_or_else(|| "42".into());
    if !guard::safe_query_value(&doc) {
        return (400, r#"{"error":"invalid doc"}"#.into());
    }
    let raw = format!("lertiva://page/edit?doc={doc}");
    let Ok(parsed) = parse_lertiva_url(&raw) else {
        return (400, r#"{"error":"bad doc"}"#.into());
    };
    match PageIntegration.handle(&LertivaRequest { url: parsed }) {
        Ok(r) => (200, r.preview_json),
        Err(e) => (500, format!(r#"{{"error":"{e}"}}"#)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_ok() {
        let (code, _) = handle("/health", "GET");
        assert_eq!(code, 200);
    }

    #[test]
    fn page_doc_route() {
        let (code, body) = handle("/v1/doc?doc=42", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("doc 42") || body.contains("\"doc_id\":\"42\""));
    }

    #[test]
    fn arc_graph_product() {
        let (code, body) = handle("/v1/graph?route=graph", "GET");
        assert_eq!(code, 200);
        assert!(body.contains("lertiva-arc"));
    }

    #[test]
    fn rejects_bad_archive_param() {
        let (code, _) = handle("/v1/preview?archive=..%2Fetc", "GET");
        assert_eq!(code, 400);
    }
}
