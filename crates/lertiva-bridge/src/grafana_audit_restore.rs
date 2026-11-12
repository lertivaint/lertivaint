//! Restore point / PITR manifest for compliance audit bucket.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditRestorePointStatus {
    pub apply_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_restore_key: &'static str,
}

pub fn grafana_audit_restore_point_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_restore_point_status() -> GrafanaAuditRestorePointStatus {
    GrafanaAuditRestorePointStatus {
        apply_script: "scripts/apply-grafana-audit-restore-point.mjs",
        verify_script: "scripts/verify-grafana-audit-restore-point.mjs",
        doc_path: "docs/deploy/grafana-audit-restore-point.md",
        example_path: "docs/deploy/grafana-audit-restore-point.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_restore_key: "LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT",
    }
}
