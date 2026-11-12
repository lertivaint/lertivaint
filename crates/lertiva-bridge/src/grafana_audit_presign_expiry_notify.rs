//! Notify when a presigned GET URL is nearing expiry for audit objects.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditPresignExpiryNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_presign_expiry_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_PRESIGN_EXPIRY_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_presign_expiry_notify_status() -> GrafanaAuditPresignExpiryNotifyStatus {
    GrafanaAuditPresignExpiryNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-presign-expiry.mjs",
        verify_script: "scripts/verify-grafana-audit-presign-expiry-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-presign-expiry-notify.md",
        example_path: "docs/deploy/grafana-audit-presign-expiry-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_PRESIGN_EXPIRY_NOTIFY",
    }
}
