//! Notify when a compliance restore point is nearing expiry.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditRestorePointExpiryNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_restore_point_expiry_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_restore_point_expiry_notify_status(
) -> GrafanaAuditRestorePointExpiryNotifyStatus {
    GrafanaAuditRestorePointExpiryNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-restore-point-expiry.mjs",
        verify_script: "scripts/verify-grafana-audit-restore-point-expiry-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-restore-point-expiry-notify.md",
        example_path: "docs/deploy/grafana-audit-restore-point-expiry-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_NOTIFY",
    }
}
