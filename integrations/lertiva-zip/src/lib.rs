//! Lertiva Zip — archive preview via `lertiva://zip/...`.

use lertiva_bridge::{
    BridgeCapability, IntegrationError, LertivaIntegration, LertivaRequest, LertivaResponse,
};
use serde::Serialize;

#[derive(Clone, Debug, Default)]
pub struct ZipIntegration;

#[derive(Serialize)]
struct ZipPreviewStub {
    stub: bool,
    archive_path: String,
    entry_count: u32,
}

impl LertivaIntegration for ZipIntegration {
    fn capability(&self) -> BridgeCapability {
        BridgeCapability::ZipPreview
    }

    fn handle(&self, req: &LertivaRequest) -> Result<LertivaResponse, IntegrationError> {
        if !req.url.path.starts_with("/preview/") {
            return Err(IntegrationError::Failed {
                message: "zip integration expects lertiva://zip/preview/<file>".into(),
            });
        }
        let archive_path = req.url.path.trim_start_matches("/preview/").to_string();
        let preview = ZipPreviewStub {
            stub: true,
            archive_path: archive_path.clone(),
            entry_count: 0,
        };
        let preview_json =
            serde_json::to_string(&preview).map_err(|e| IntegrationError::Failed {
                message: e.to_string(),
            })?;
        Ok(LertivaResponse {
            capability: self.capability(),
            title: format!("Zip: {archive_path}"),
            preview_json,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lertiva_bridge::parse_lertiva_url;

    #[test]
    fn preview_stub_json() {
        let url = parse_lertiva_url("lertiva://zip/preview/demo.zip").unwrap();
        let resp = ZipIntegration.handle(&LertivaRequest { url }).unwrap();
        assert!(resp.preview_json.contains("demo.zip"));
    }
}
