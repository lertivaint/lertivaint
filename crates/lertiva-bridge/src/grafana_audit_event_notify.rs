//! Event notification when compliance audit objects change.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditEventNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub topic_arn: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_event_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_EVENT_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_event_notify_status() -> GrafanaAuditEventNotifyStatus {
    GrafanaAuditEventNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-event.mjs",
        verify_script: "scripts/verify-grafana-audit-event-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-event-notify.md",
        example_path: "docs/deploy/grafana-audit-event-notify.example.json",
        topic_arn: "arn:aws:sns:eu-central-1:lertivaint:grafana-audit-events",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_EVENT_NOTIFY",
    }
}
