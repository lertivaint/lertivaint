//! Notify when audit event notify marker exceeds stale threshold.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditEventNotifyStaleNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_event_notify_stale_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_EVENT_NOTIFY_STALE_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_event_notify_stale_notify_status() -> GrafanaAuditEventNotifyStaleNotifyStatus
{
    GrafanaAuditEventNotifyStaleNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-event-notify-stale.mjs",
        verify_script: "scripts/verify-grafana-audit-event-notify-stale-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-event-notify-stale-notify.md",
        example_path: "docs/deploy/grafana-audit-event-notify-stale-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_EVENT_NOTIFY_STALE_NOTIFY",
    }
}
