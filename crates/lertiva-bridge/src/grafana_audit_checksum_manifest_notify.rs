//! Notify when checksum manifest is published for compliance audit bucket.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditChecksumManifestNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_checksum_manifest_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_checksum_manifest_notify_status() -> GrafanaAuditChecksumManifestNotifyStatus {
    GrafanaAuditChecksumManifestNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-checksum-manifest.mjs",
        verify_script: "scripts/verify-grafana-audit-checksum-manifest-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-checksum-manifest-notify.md",
        example_path: "docs/deploy/grafana-audit-checksum-manifest-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST_NOTIFY",
    }
}
