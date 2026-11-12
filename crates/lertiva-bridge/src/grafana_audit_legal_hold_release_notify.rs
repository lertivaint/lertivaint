//! Notify when a legal hold is released on compliance audit objects.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditLegalHoldReleaseNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_legal_hold_release_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_RELEASE_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_legal_hold_release_notify_status() -> GrafanaAuditLegalHoldReleaseNotifyStatus
{
    GrafanaAuditLegalHoldReleaseNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-legal-hold-release.mjs",
        verify_script: "scripts/verify-grafana-audit-legal-hold-release-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-legal-hold-release-notify.md",
        example_path: "docs/deploy/grafana-audit-legal-hold-release-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_RELEASE_NOTIFY",
    }
}
