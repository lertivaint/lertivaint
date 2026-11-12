//! Notify when cross-region replication completes for compliance audit objects.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditReplicateNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_replicate_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_REPLICATE_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_replicate_notify_status() -> GrafanaAuditReplicateNotifyStatus {
    GrafanaAuditReplicateNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-replicate.mjs",
        verify_script: "scripts/verify-grafana-audit-replicate-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-replicate-notify.md",
        example_path: "docs/deploy/grafana-audit-replicate-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_REPLICATE_NOTIFY",
    }
}
