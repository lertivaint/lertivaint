//! Glacier / deep-archive transition for aged audit objects.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditGlacierTransitionStatus {
    pub transition_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub policy_example_path: &'static str,
    pub object_key: &'static str,
    pub env_transition_key: &'static str,
}

pub fn grafana_audit_glacier_transition_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_GLACIER_TRANSITION")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_glacier_transition_status() -> GrafanaAuditGlacierTransitionStatus {
    GrafanaAuditGlacierTransitionStatus {
        transition_script: "scripts/transition-grafana-audit-glacier.mjs",
        verify_script: "scripts/verify-grafana-audit-glacier.mjs",
        doc_path: "docs/deploy/grafana-audit-glacier-transition.md",
        policy_example_path: "docs/deploy/grafana-audit-glacier-policy.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_transition_key: "LERTIVAINT_GRAFANA_AUDIT_GLACIER_TRANSITION",
    }
}
