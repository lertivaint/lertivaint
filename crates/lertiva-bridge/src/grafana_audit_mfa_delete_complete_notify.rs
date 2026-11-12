//! Notify when MFA delete completes for compliance audit bucket objects.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditMfaDeleteCompleteNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_mfa_delete_complete_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_MFA_DELETE_COMPLETE_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_mfa_delete_complete_notify_status() -> GrafanaAuditMfaDeleteCompleteNotifyStatus
{
    GrafanaAuditMfaDeleteCompleteNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-mfa-delete-complete.mjs",
        verify_script: "scripts/verify-grafana-audit-mfa-delete-complete-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-mfa-delete-complete-notify.md",
        example_path: "docs/deploy/grafana-audit-mfa-delete-complete-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_MFA_DELETE_COMPLETE_NOTIFY",
    }
}
