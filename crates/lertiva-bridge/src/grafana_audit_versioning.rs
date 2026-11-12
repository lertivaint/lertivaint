//! S3 object versioning for Grafana audit compliance JSONL.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditObjectVersionStatus {
    pub version_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub manifest_example_path: &'static str,
    pub object_key: &'static str,
    pub env_version_key: &'static str,
}

pub fn grafana_audit_object_version_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_OBJECT_VERSION")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_object_version_status() -> GrafanaAuditObjectVersionStatus {
    GrafanaAuditObjectVersionStatus {
        version_script: "scripts/version-grafana-audit-object.mjs",
        verify_script: "scripts/verify-grafana-audit-object-version.mjs",
        doc_path: "docs/deploy/grafana-audit-object-version.md",
        manifest_example_path: "docs/deploy/grafana-audit-version-manifest.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_version_key: "LERTIVAINT_GRAFANA_AUDIT_OBJECT_VERSION",
    }
}
