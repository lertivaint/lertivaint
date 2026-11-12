//! Notify when audit presign URL exceeds stale expiry threshold.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditPresignExpiryStaleNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_presign_expiry_stale_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_PRESIGN_EXPIRY_STALE_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_presign_expiry_stale_notify_status(
) -> GrafanaAuditPresignExpiryStaleNotifyStatus {
    GrafanaAuditPresignExpiryStaleNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-presign-expiry-stale.mjs",
        verify_script: "scripts/verify-grafana-audit-presign-expiry-stale-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-presign-expiry-stale-notify.md",
        example_path: "docs/deploy/grafana-audit-presign-expiry-stale-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_PRESIGN_EXPIRY_STALE_NOTIFY",
    }
}
