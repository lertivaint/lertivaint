//! WORM / object-lock compliance mode on audit bucket objects.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditWormLockStatus {
    pub apply_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_worm_key: &'static str,
}

pub fn grafana_audit_worm_lock_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_worm_lock_status() -> GrafanaAuditWormLockStatus {
    GrafanaAuditWormLockStatus {
        apply_script: "scripts/apply-grafana-audit-worm-lock.mjs",
        verify_script: "scripts/verify-grafana-audit-worm-lock.mjs",
        doc_path: "docs/deploy/grafana-audit-worm-lock.md",
        example_path: "docs/deploy/grafana-audit-worm-lock.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_worm_key: "LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK",
    }
}
