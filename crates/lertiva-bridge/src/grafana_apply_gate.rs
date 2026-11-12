//! Org gate for live Grafana contact apply (spike).

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaOrgApplyGateStatus {
    pub env_gate_key: &'static str,
    pub doc_path: &'static str,
    pub manifest_path: &'static str,
    pub verify_script: &'static str,
}

pub fn grafana_org_apply_gate_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_ORG_APPLY_GATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_org_apply_gate_status() -> GrafanaOrgApplyGateStatus {
    GrafanaOrgApplyGateStatus {
        env_gate_key: "LERTIVAINT_GRAFANA_ORG_APPLY_GATE",
        doc_path: "docs/deploy/grafana-org-apply-gate.md",
        manifest_path: "docs/deploy/grafana-org-apply-gate.json",
        verify_script: "scripts/verify-grafana-org-apply-gate.mjs",
    }
}
