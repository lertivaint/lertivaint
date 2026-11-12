//! Object-lock legal hold on compliance audit objects.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditLegalHoldStatus {
    pub apply_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_hold_key: &'static str,
}

pub fn grafana_audit_legal_hold_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_legal_hold_status() -> GrafanaAuditLegalHoldStatus {
    GrafanaAuditLegalHoldStatus {
        apply_script: "scripts/apply-grafana-audit-legal-hold.mjs",
        verify_script: "scripts/verify-grafana-audit-legal-hold.mjs",
        doc_path: "docs/deploy/grafana-audit-legal-hold.md",
        example_path: "docs/deploy/grafana-audit-legal-hold.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_hold_key: "LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD",
    }
}
