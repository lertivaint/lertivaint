//! Notify when audit ship completion marker exceeds stale threshold.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditShipCompletionStaleNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_ship_completion_stale_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_SHIP_COMPLETION_STALE_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_ship_completion_stale_notify_status(
) -> GrafanaAuditShipCompletionStaleNotifyStatus {
    GrafanaAuditShipCompletionStaleNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-ship-completion-stale.mjs",
        verify_script: "scripts/verify-grafana-audit-ship-completion-stale-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-ship-completion-stale-notify.md",
        example_path: "docs/deploy/grafana-audit-ship-completion-stale-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_SHIP_COMPLETION_STALE_NOTIFY",
    }
}
