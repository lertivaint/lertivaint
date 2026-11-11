//! Lertica Arc — bookmarks / graph bridge via `lertiva://arc/...`.

use lertiva_bridge::{
    BridgeCapability, IntegrationError, LertivaIntegration, LertivaRequest, LertivaResponse,
};
use serde::Serialize;

#[derive(Clone, Debug, Default)]
pub struct ArcIntegration;

#[derive(Serialize)]
struct ArcGraphStub {
    stub: bool,
    route: String,
    nodes: u32,
    edges: u32,
}

impl LertivaIntegration for ArcIntegration {
    fn capability(&self) -> BridgeCapability {
        BridgeCapability::ArcBookmarks
    }

    fn handle(&self, req: &LertivaRequest) -> Result<LertivaResponse, IntegrationError> {
        let preview = ArcGraphStub {
            stub: true,
            route: req.url.path.clone(),
            nodes: 0,
            edges: 0,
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
