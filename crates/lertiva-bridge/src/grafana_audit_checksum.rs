//! SHA-256 checksum manifest for compliance audit objects.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditChecksumManifestStatus {
    pub manifest_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_manifest_key: &'static str,
}

pub fn grafana_audit_checksum_manifest_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_checksum_manifest_status() -> GrafanaAuditChecksumManifestStatus {
    GrafanaAuditChecksumManifestStatus {
        manifest_script: "scripts/manifest-grafana-audit-checksum.mjs",
        verify_script: "scripts/verify-grafana-audit-checksum-manifest.mjs",
        doc_path: "docs/deploy/grafana-audit-checksum-manifest.md",
        example_path: "docs/deploy/grafana-audit-checksum-manifest.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_manifest_key: "LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST",
    }
}
