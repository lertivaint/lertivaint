//! Lertiva Page — editor ↔ explorer via `lertiva://page/...`.

use lertiva_bridge::{
    BridgeCapability, IntegrationError, LertivaIntegration, LertivaRequest, LertivaResponse,
};
use serde::Serialize;

#[derive(Clone, Debug, Default)]
pub struct PageIntegration;

#[derive(Serialize)]
struct PageSessionStub {
    stub: bool,
    doc_id: String,
    mode: &'static str,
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
        let preview = PageSessionStub {
            stub: true,
            doc_id: doc_id.clone(),
            mode: "edit",
        };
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
