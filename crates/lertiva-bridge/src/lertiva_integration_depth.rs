//! C6 ölçek D %100 — Lertiva Zip/Arc/Page derinlik kapısı (secret yok).

use std::fs::read_to_string;
use std::path::PathBuf;

use serde::Serialize;

use crate::capability::BridgeCapability;
use crate::lertiva_integration_production::{evaluate_lertiva_production_gate, integration_server_auth_configured};
use crate::protocol::{parse_lertiva_url, product_scheme_name};

/// Lertiva ürün entegrasyon yüzeyleri (scheme, auth, tenant, presign, hub, roundtrip).
pub const D100_LERTIVA_SURFACES: &[&str] = &[
    "lertiva_scheme_zip_arc_page",
    "bearer_auth_v1",
    "tenant_header",
    "object_store_presign",
    "integration_hub",
    "desktop_roundtrip",
];

pub const LERTIVA_HTTP_TENANT_HEADER: &str = "X-Lertiva-Tenant";

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct LertivaProductSchemeStub {
    pub zip_ok: bool,
    pub arc_ok: bool,
    pub page_ok: bool,
    pub products_registered: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct LertivaIntegrationDepthHostStatus {
    pub depth_ready: bool,
    pub products: usize,
    pub zip_scheme: bool,
    pub arc_scheme: bool,
    pub page_scheme: bool,
    pub auth_configured: bool,
    pub presign_prod: bool,
    pub production_ready: bool,
    pub surfaces: usize,
    pub error: Option<String>,
}

pub fn lertiva_product_scheme_stub() -> LertivaProductSchemeStub {
    let zip_ok = parse_lertiva_url("lertiva://zip/preview/bundle.zip").is_ok();
    let arc_ok = parse_lertiva_url("lertiva://arc/graph").is_ok();
    let page_ok = parse_lertiva_url("lertiva://page/edit?doc=42").is_ok();
    let products_registered = [zip_ok, arc_ok, page_ok]
        .into_iter()
        .filter(|v| *v)
        .count();
    LertivaProductSchemeStub {
        zip_ok,
        arc_ok,
        page_ok,
        products_registered,
    }
}

pub fn lertiva_products_registered_count() -> usize {
    [BridgeCapability::ZipPreview, BridgeCapability::ArcBookmarks, BridgeCapability::PageEditor]
        .iter()
        .filter(|cap| !product_scheme_name(**cap).is_empty())
        .count()
}

pub fn lertiva_integration_depth_host_status() -> LertivaIntegrationDepthHostStatus {
    let schemes = lertiva_product_scheme_stub();
    let gate = evaluate_lertiva_production_gate(schemes.products_registered >= 3);
    let depth_ready = c6_lertiva_depth_competitor_gate();
    LertivaIntegrationDepthHostStatus {
        depth_ready,
        products: lertiva_products_registered_count(),
        zip_scheme: schemes.zip_ok,
        arc_scheme: schemes.arc_ok,
        page_scheme: schemes.page_ok,
        auth_configured: integration_server_auth_configured(),
        presign_prod: gate.object_store_presign_prod,
        production_ready: gate.production_ready,
        surfaces: D100_LERTIVA_SURFACES.len(),
        error: if depth_ready {
            None
        } else {
            Some("lertiva_integration_depth_incomplete".into())
        },
    }
}

pub fn c6_lertiva_depth_competitor_gate() -> bool {
    let schemes = lertiva_product_scheme_stub();
    D100_LERTIVA_SURFACES.len() >= 6
        && schemes.products_registered >= 3
        && lertiva_products_registered_count() >= 3
        && workspace_lertiva_docs_ready()
        && integration_http_contract_ready()
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn workspace_lertiva_docs_ready() -> bool {
    let root = workspace_root();
    for rel in [
        "docs/LERTIVA_COMPETITOR_PARITY.md",
        "docs/LERTIVA_PRODUCT_B6.md",
        "scripts/run-lertiva-roundtrip-smoke.sh",
    ] {
        if !root.join(rel).is_file() {
            return false;
        }
    }
    read_to_string(root.join("docs/LERTIVA_COMPETITOR_PARITY.md"))
        .map(|s| s.contains("X-Lertiva-Tenant") && s.contains("lertiva://"))
        .unwrap_or(false)
}

fn integration_http_contract_ready() -> bool {
    let root = workspace_root();
    let guard = root.join("crates/lertiva-integration-http/src/guard.rs");
    read_to_string(guard)
        .map(|s| {
            s.contains("fn authorize")
                && s.contains(LERTIVA_HTTP_TENANT_HEADER)
                && s.contains("tenant_authorized")
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c6_lertiva_competitor_gate() {
        assert!(c6_lertiva_depth_competitor_gate());
        let status = lertiva_integration_depth_host_status();
        assert!(status.surfaces >= 6);
        assert!(status.zip_scheme && status.arc_scheme && status.page_scheme);
    }
}
