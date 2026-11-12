//! Post-manifest inventory verification for compliance audit objects.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditInventoryVerifyStatus {
    pub verify_script: &'static str,
    pub verify_runner_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub manifest_example_path: &'static str,
    pub env_verify_key: &'static str,
}

pub fn grafana_audit_inventory_verify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_INVENTORY_VERIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_inventory_verify_status() -> GrafanaAuditInventoryVerifyStatus {
    GrafanaAuditInventoryVerifyStatus {
        verify_script: "scripts/verify-grafana-audit-inventory-verify.mjs",
        verify_runner_script: "scripts/run-grafana-audit-inventory-verify.mjs",
        doc_path: "docs/deploy/grafana-audit-inventory-verify.md",
        example_path: "docs/deploy/grafana-audit-inventory-verify.example.json",
        manifest_example_path: "docs/deploy/grafana-audit-inventory-manifest.example.json",
        env_verify_key: "LERTIVAINT_GRAFANA_AUDIT_INVENTORY_VERIFY",
    }
}
