//! Lertiva Page — editor ↔ explorer via `lertiva://page/...`.

use lertiva_bridge::{
    integration_data_root, resolve_under_root, service_get, BridgeCapability, IntegrationError,
    LertivaIntegration, LertivaRequest, LertivaResponse,
};
use serde::Deserialize;
use serde::Serialize;
use std::fs;

#[derive(Clone, Debug, Default)]
pub struct PageIntegration;

#[derive(Serialize, Deserialize)]
struct PageSessionPreview {
    #[serde(default = "default_source_file")]
    source: String,
    doc_id: String,
    mode: String,
    excerpt: String,
    bytes: u64,
    stub_fallback: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

fn default_source_file() -> String {
    "file".into()
}

impl LertivaIntegration for PageIntegration {
    fn capability(&self) -> BridgeCapability {
        BridgeCapability::PageEditor
    }

    fn handle(&self, req: &LertivaRequest) -> Result<LertivaResponse, IntegrationError> {
        let doc_id = req
            .url
            .query
            .as_deref()
            .and_then(|q| q.strip_prefix("doc="))
            .unwrap_or("draft")
            .to_string();
        let preview = fetch_doc(&doc_id);
        let preview_json =
            serde_json::to_string(&preview).map_err(|e| IntegrationError::Failed {
                message: e.to_string(),
            })?;
        Ok(LertivaResponse {
            capability: self.capability(),
            title: format!("Page: {doc_id}"),
            preview_json,
        })
    }
}

fn fetch_doc(doc_id: &str) -> PageSessionPreview {
    if let Some(p) = try_service_doc(doc_id) {
        return p;
    }
    match load_doc(doc_id) {
        Ok(text) => PageSessionPreview {
            source: "file".into(),
            doc_id: doc_id.to_string(),
            mode: "edit".into(),
            excerpt: excerpt(&text),
            bytes: text.len() as u64,
            stub_fallback: false,
            error: None,
        },
        Err(err) => PageSessionPreview {
            source: "file".into(),
            doc_id: doc_id.to_string(),
            mode: "edit".into(),
            excerpt: String::new(),
            bytes: 0,
            stub_fallback: true,
            error: Some(err),
        },
    }
}

fn try_service_doc(doc_id: &str) -> Option<PageSessionPreview> {
    let path = format!("v1/doc?doc={doc_id}");
    let body = service_get("LERTIVAINT_PAGE_SERVICE_URL", &path).ok()?;
    serde_json::from_str::<PageSessionPreview>(&body)
        .ok()
        .map(|mut p| {
            p.source = "service".into();
            p.stub_fallback = false;
            p
        })
}

fn load_doc(doc_id: &str) -> Result<String, String> {
    if doc_id.contains("..") || doc_id.contains('/') {
        return Err("invalid doc id".into());
    }
    let rel = format!("page/docs/{doc_id}.md");
    let path = resolve_under_root(&integration_data_root(), &rel)?;
    fs::read_to_string(path).map_err(|e| e.to_string())
}

fn excerpt(text: &str) -> String {
    const MAX: usize = 240;
    if text.len() <= MAX {
        text.to_string()
    } else {
        format!("{}…", &text[..MAX])
    }
}
