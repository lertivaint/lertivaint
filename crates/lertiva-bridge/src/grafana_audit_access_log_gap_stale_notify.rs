//! Notify when audit access log gap exceeds stale threshold.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditAccessLogGapStaleNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_access_log_gap_stale_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_GAP_STALE_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_access_log_gap_stale_notify_status(
) -> GrafanaAuditAccessLogGapStaleNotifyStatus {
    GrafanaAuditAccessLogGapStaleNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-access-log-gap-stale.mjs",
        verify_script: "scripts/verify-grafana-audit-access-log-gap-stale-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-access-log-gap-stale-notify.md",
        example_path: "docs/deploy/grafana-audit-access-log-gap-stale-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_GAP_STALE_NOTIFY",
    }
}
