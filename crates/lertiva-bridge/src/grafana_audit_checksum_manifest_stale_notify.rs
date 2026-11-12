//! Notify when compliance checksum manifest exceeds stale threshold.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditChecksumManifestStaleNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_checksum_manifest_stale_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST_STALE_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_checksum_manifest_stale_notify_status(
) -> GrafanaAuditChecksumManifestStaleNotifyStatus {
    GrafanaAuditChecksumManifestStaleNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-checksum-manifest-stale.mjs",
        verify_script: "scripts/verify-grafana-audit-checksum-manifest-stale-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-checksum-manifest-stale-notify.md",
        example_path: "docs/deploy/grafana-audit-checksum-manifest-stale-notify.example.json",
        object_key: "compliance/checksum-manifest.json",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST_STALE_NOTIFY",
    }
}
