//! Grafana contact apply audit log export (spike).

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaApplyAuditExportStatus {
    pub export_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub env_export_key: &'static str,
}

pub fn grafana_apply_audit_export_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_APPLY_AUDIT_EXPORT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_apply_audit_export_status() -> GrafanaApplyAuditExportStatus {
    GrafanaApplyAuditExportStatus {
        export_script: "scripts/export-grafana-apply-audit.mjs",
        verify_script: "scripts/verify-grafana-apply-audit-export.mjs",
        doc_path: "docs/deploy/grafana-apply-audit-export.md",
        example_path: "docs/grafana/apply-audit.example.jsonl",
        env_export_key: "LERTIVAINT_GRAFANA_APPLY_AUDIT_EXPORT",
    }
}
