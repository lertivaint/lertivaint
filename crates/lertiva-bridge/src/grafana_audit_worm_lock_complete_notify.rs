//! Notify when WORM object lock completes on compliance audit bucket.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditWormLockCompleteNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_worm_lock_complete_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK_COMPLETE_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_worm_lock_complete_notify_status() -> GrafanaAuditWormLockCompleteNotifyStatus
{
    GrafanaAuditWormLockCompleteNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-worm-lock-complete.mjs",
        verify_script: "scripts/verify-grafana-audit-worm-lock-complete-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-worm-lock-complete-notify.md",
        example_path: "docs/deploy/grafana-audit-worm-lock-complete-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK_COMPLETE_NOTIFY",
    }
}
