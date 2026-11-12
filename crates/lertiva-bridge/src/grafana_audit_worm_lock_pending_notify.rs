//! Notify when WORM object lock remains pending on compliance audit bucket.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditWormLockPendingNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_worm_lock_pending_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK_PENDING_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_worm_lock_pending_notify_status() -> GrafanaAuditWormLockPendingNotifyStatus {
    GrafanaAuditWormLockPendingNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-worm-lock-pending.mjs",
        verify_script: "scripts/verify-grafana-audit-worm-lock-pending-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-worm-lock-pending-notify.md",
        example_path: "docs/deploy/grafana-audit-worm-lock-pending-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK_PENDING_NOTIFY",
    }
}
