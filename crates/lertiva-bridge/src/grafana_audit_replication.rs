//! Cross-region replication lock for compliance audit objects.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditReplicationLockStatus {
    pub apply_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_lock_key: &'static str,
}

pub fn grafana_audit_replication_lock_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LOCK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_replication_lock_status() -> GrafanaAuditReplicationLockStatus {
    GrafanaAuditReplicationLockStatus {
        apply_script: "scripts/apply-grafana-audit-replication-lock.mjs",
        verify_script: "scripts/verify-grafana-audit-replication-lock.mjs",
        doc_path: "docs/deploy/grafana-audit-replication-lock.md",
        example_path: "docs/deploy/grafana-audit-replication-lock.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_lock_key: "LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LOCK",
    }
}
