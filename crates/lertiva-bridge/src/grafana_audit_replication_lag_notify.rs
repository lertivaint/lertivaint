//! Notify when cross-region audit replication exceeds lag threshold.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditReplicationLagNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_replication_lag_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LAG_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_replication_lag_notify_status() -> GrafanaAuditReplicationLagNotifyStatus {
    GrafanaAuditReplicationLagNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-replication-lag.mjs",
        verify_script: "scripts/verify-grafana-audit-replication-lag-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-replication-lag-notify.md",
        example_path: "docs/deploy/grafana-audit-replication-lag-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LAG_NOTIFY",
    }
}
