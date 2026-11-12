//! Inventory manifest listing for compliance audit objects.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditInventoryManifestStatus {
    pub manifest_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_prefix: &'static str,
    pub env_manifest_key: &'static str,
}

pub fn grafana_audit_inventory_manifest_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_INVENTORY_MANIFEST")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_inventory_manifest_status() -> GrafanaAuditInventoryManifestStatus {
    GrafanaAuditInventoryManifestStatus {
        manifest_script: "scripts/manifest-grafana-audit-inventory.mjs",
        verify_script: "scripts/verify-grafana-audit-inventory-manifest.mjs",
        doc_path: "docs/deploy/grafana-audit-inventory-manifest.md",
        example_path: "docs/deploy/grafana-audit-inventory-manifest.example.json",
        object_prefix: "compliance/grafana-apply-audit",
        env_manifest_key: "LERTIVAINT_GRAFANA_AUDIT_INVENTORY_MANIFEST",
    }
}
