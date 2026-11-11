//! Lertiva Zip — archive preview via `lertiva://zip/...`.

use lertiva_bridge::{
    integration_data_root, resolve_under_root, service_get, BridgeCapability, IntegrationError,
    LertivaIntegration, LertivaRequest, LertivaResponse,
};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::BufReader;
use zip::read::ZipArchive;

#[derive(Clone, Debug, Default)]
pub struct ZipIntegration;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ZipPreview {
    #[serde(default = "default_source_file")]
    source: String,
    archive_path: String,
    entry_count: u32,
    entries: Vec<String>,
    total_uncompressed: u64,
    stub_fallback: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

fn default_source_file() -> String {
    "file".into()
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
        let archive_rel = req.url.path.trim_start_matches("/preview/");
        let preview = fetch_zip_preview(archive_rel);
        let preview_json =
            serde_json::to_string(&preview).map_err(|e| IntegrationError::Failed {
                message: e.to_string(),
            })?;
        Ok(LertivaResponse {
            capability: self.capability(),
            title: format!("Zip: {}", preview.archive_path),
            preview_json,
        })
    }
}

fn fetch_zip_preview(archive_rel: &str) -> ZipPreview {
    if let Some(p) = try_service_preview(archive_rel) {
        return p;
    }
    match read_zip_preview(archive_rel) {
        Ok(mut p) => {
            p.source = "file".into();
            p
        }
        Err(err) => ZipPreview {
            source: "file".into(),
            archive_path: archive_rel.to_string(),
            entry_count: 0,
            entries: vec![],
            total_uncompressed: 0,
            stub_fallback: true,
            error: Some(err),
        },
    }
}

fn try_service_preview(archive_rel: &str) -> Option<ZipPreview> {
    let path = format!("v1/preview?archive={}", urlencoding_simple(archive_rel));
    let body = service_get("LERTIVAINT_ZIP_SERVICE_URL", &path).ok()?;
    serde_json::from_str::<ZipPreview>(&body).ok().map(|mut p| {
        p.source = "service".into();
        p.stub_fallback = false;
        p
    })
}

fn urlencoding_simple(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '.' | '/' => c.to_string(),
            _ => format!("%{:02X}", c as u8),
        })
        .collect()
}

fn read_zip_preview(archive_rel: &str) -> Result<ZipPreview, String> {
    let root = integration_data_root();
    let path = resolve_under_root(&root, archive_rel)?;
    let file = File::open(&path).map_err(|e| e.to_string())?;
    let reader = BufReader::new(file);
    let mut archive = ZipArchive::new(reader).map_err(|e| e.to_string())?;
    let entry_count = archive.len() as u32;
    let mut entries = Vec::new();
    let mut total_uncompressed = 0u64;
    let limit = 32usize;
    for i in 0..archive.len().min(limit) {
        let file = archive.by_index(i).map_err(|e| e.to_string())?;
        total_uncompressed += file.size();
        entries.push(file.name().map_err(|e| e.to_string())?.to_string());
    }
    Ok(ZipPreview {
        source: "file".into(),
        archive_path: archive_rel.to_string(),
        entry_count,
        entries,
        total_uncompressed,
        stub_fallback: false,
        error: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use lertiva_bridge::parse_lertiva_url;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    #[test]
    fn reads_fixture_zip() {
        let root = integration_data_root();
        std::fs::create_dir_all(&root).ok();
        let path = root.join("demo.zip");
        let file = std::fs::File::create(&path).unwrap();
        let mut zip = ZipWriter::new(file);
        zip.start_file("hello.txt", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"hello").unwrap();
        zip.finish().unwrap();

        let url = parse_lertiva_url("lertiva://zip/preview/demo.zip").unwrap();
        let resp = ZipIntegration.handle(&LertivaRequest { url }).unwrap();
        assert!(resp.preview_json.contains("hello.txt"));
        assert!(!resp.preview_json.contains("\"stub_fallback\":true"));
    }
}
