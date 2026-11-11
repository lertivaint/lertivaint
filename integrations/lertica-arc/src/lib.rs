//! Lertica Arc — bookmarks / graph bridge via `lertiva://arc/...`.

use lertiva_bridge::{
    integration_data_root, resolve_under_root, BridgeCapability, IntegrationError,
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

#[derive(Serialize)]
struct ArcGraphPreview {
    route: String,
    nodes: u32,
    edges: u32,
    labels: Vec<String>,
    stub_fallback: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

impl LertivaIntegration for ArcIntegration {
    fn capability(&self) -> BridgeCapability {
        BridgeCapability::ArcBookmarks
    }

    fn handle(&self, req: &LertivaRequest) -> Result<LertivaResponse, IntegrationError> {
        let route = req.url.path.trim_start_matches('/');
        let preview = match load_graph(route) {
            Ok(p) => p,
            Err(err) => ArcGraphPreview {
                route: req.url.path.clone(),
                nodes: 0,
                edges: 0,
                labels: vec![],
                stub_fallback: true,
                error: Some(err),
            },
        };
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
    Ok(ArcGraphPreview {
        route: format!("/{route}"),
        nodes: graph.nodes.len() as u32,
        edges: graph.edges.len() as u32,
        labels: graph.nodes,
        stub_fallback: false,
        error: None,
    })
}
