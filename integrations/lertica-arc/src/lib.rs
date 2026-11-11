//! Lertica Arc — bookmarks / graph bridge via `lertiva://arc/...`.

use lertiva_bridge::{
    integration_data_root, resolve_under_root, service_get, BridgeCapability, IntegrationError,
    LertivaIntegration, LertivaRequest, LertivaResponse,
};
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Clone, Debug, Default)]
pub struct ArcIntegration;

#[derive(Serialize, Deserialize)]
struct ArcGraphFile {
    nodes: Vec<String>,
    edges: Vec<[String; 2]>,
}

#[derive(Serialize, Deserialize)]
struct ArcProductMeta {
    product_id: String,
    product_url: String,
    archive_formats: Vec<String>,
    lertiva_archive: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct ArcArchiveLink {
    label: String,
    format: String,
    open_url: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct ArcGraphPreview {
    #[serde(default = "default_source_file")]
    source: String,
    route: String,
    nodes: u32,
    edges: u32,
    labels: Vec<String>,
    #[serde(default)]
    edges_detail: Vec<[String; 2]>,
    #[serde(default = "default_product_meta")]
    product: ArcProductMeta,
    #[serde(default)]
    archive_links: Vec<ArcArchiveLink>,
    stub_fallback: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

fn default_product_meta() -> ArcProductMeta {
    ArcProductMeta {
        product_id: "lertiva-arc".into(),
        product_url: "https://winlrt.com.tr/urunler/lertiva-arc/".into(),
        archive_formats: vec!["7z".into(), "rar".into(), "zip".into()],
        lertiva_archive: "1.0.1".into(),
    }
}

fn archive_format(label: &str) -> Option<&'static str> {
    let lower = label.to_ascii_lowercase();
    if lower.ends_with(".7z") {
        Some("7z")
    } else if lower.ends_with(".rar") {
        Some("rar")
    } else if lower.ends_with(".zip") {
        Some("zip")
    } else {
        None
    }
}

fn archive_open_url(label: &str) -> Option<String> {
    archive_format(label).map(|_| format!("lertiva://zip/preview/{label}"))
}

fn build_archive_links(labels: &[String]) -> Vec<ArcArchiveLink> {
    labels
        .iter()
        .filter_map(|label| {
            let fmt = archive_format(label)?;
            Some(ArcArchiveLink {
                label: label.clone(),
                format: fmt.into(),
                open_url: archive_open_url(label),
            })
        })
        .collect()
}

fn default_source_file() -> String {
    "file".into()
}

impl LertivaIntegration for ArcIntegration {
    fn capability(&self) -> BridgeCapability {
        BridgeCapability::ArcBookmarks
    }

    fn handle(&self, req: &LertivaRequest) -> Result<LertivaResponse, IntegrationError> {
        let route = req.url.path.trim_start_matches('/');
        let preview = fetch_graph(route, &req.url.path);
        let preview_json =
            serde_json::to_string(&preview).map_err(|e| IntegrationError::Failed {
                message: e.to_string(),
            })?;
        Ok(LertivaResponse {
            capability: self.capability(),
            title: "Arc graph".into(),
            preview_json,
        })
    }
}

fn fetch_graph(route: &str, full_path: &str) -> ArcGraphPreview {
    let q = if route.is_empty() || route == "/" {
        "graph".to_string()
    } else {
        route.to_string()
    };
    if let Some(p) = try_service_graph(&q) {
        return p;
    }
    match load_graph(route) {
        Ok(mut p) => {
            p.source = "file".into();
            p
        }
        Err(err) => ArcGraphPreview {
            source: "file".into(),
            route: full_path.to_string(),
            nodes: 0,
            edges: 0,
            labels: vec![],
            edges_detail: vec![],
            product: default_product_meta(),
            archive_links: vec![],
            stub_fallback: true,
            error: Some(err),
        },
    }
}

fn try_service_graph(route: &str) -> Option<ArcGraphPreview> {
    let path = format!("v1/graph?route={route}");
    let body = service_get("LERTIVAINT_ARC_SERVICE_URL", &path).ok()?;
    serde_json::from_str::<ArcGraphPreview>(&body)
        .ok()
        .map(|mut p| {
            p.source = "service".into();
            p.stub_fallback = false;
            p
        })
}

fn load_graph(route: &str) -> Result<ArcGraphPreview, String> {
    let rel = if route.is_empty() || route == "/" {
        "arc/graph.json".to_string()
    } else {
        format!("arc/{route}.json")
    };
    let root = integration_data_root();
    let path = resolve_under_root(&root, &rel)?;
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let graph: ArcGraphFile = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let archive_links = build_archive_links(&graph.nodes);
    Ok(ArcGraphPreview {
        source: "file".into(),
        route: format!("/{route}"),
        nodes: graph.nodes.len() as u32,
        edges: graph.edges.len() as u32,
        labels: graph.nodes.clone(),
        edges_detail: graph.edges,
        product: default_product_meta(),
        archive_links,
        stub_fallback: false,
        error: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_archive_formats() {
        assert_eq!(archive_format("demo.7z"), Some("7z"));
        assert_eq!(archive_format("a.RAR"), Some("rar"));
        assert_eq!(archive_format("lertiva.zip"), Some("zip"));
        assert!(archive_format("example.com").is_none());
    }
}
