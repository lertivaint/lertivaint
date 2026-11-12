//! S3/object lifecycle tag for Grafana audit compliance objects.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditLifecycleTagStatus {
    pub tag_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub tag_example_path: &'static str,
    pub object_key: &'static str,
    pub env_tag_key: &'static str,
}

pub fn grafana_audit_lifecycle_tag_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_LIFECYCLE_TAG")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_lifecycle_tag_status() -> GrafanaAuditLifecycleTagStatus {
    GrafanaAuditLifecycleTagStatus {
        tag_script: "scripts/tag-grafana-audit-lifecycle.mjs",
        verify_script: "scripts/verify-grafana-audit-lifecycle-tag.mjs",
        doc_path: "docs/deploy/grafana-audit-lifecycle-tag.md",
        tag_example_path: "docs/deploy/grafana-audit-lifecycle-tags.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_tag_key: "LERTIVAINT_GRAFANA_AUDIT_LIFECYCLE_TAG",
    }
}
