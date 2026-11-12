//! Notify when audit legal-hold pending exceeds stale threshold.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditLegalHoldPendingStaleNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_legal_hold_pending_stale_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_PENDING_STALE_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_legal_hold_pending_stale_notify_status(
) -> GrafanaAuditLegalHoldPendingStaleNotifyStatus {
    GrafanaAuditLegalHoldPendingStaleNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-legal-hold-pending-stale.mjs",
        verify_script: "scripts/verify-grafana-audit-legal-hold-pending-stale-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-legal-hold-pending-stale-notify.md",
        example_path: "docs/deploy/grafana-audit-legal-hold-pending-stale-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_PENDING_STALE_NOTIFY",
    }
}
