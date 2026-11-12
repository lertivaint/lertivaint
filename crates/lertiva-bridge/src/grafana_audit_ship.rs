//! Ship Grafana apply audit JSONL to object store (spike).

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditObjectStoreStatus {
    pub ship_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub object_key: &'static str,
    pub env_ship_key: &'static str,
}

pub fn grafana_audit_object_store_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_OBJECT_STORE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_object_store_status() -> GrafanaAuditObjectStoreStatus {
    GrafanaAuditObjectStoreStatus {
        ship_script: "scripts/ship-grafana-apply-audit.mjs",
        verify_script: "scripts/verify-grafana-audit-object-store.mjs",
        doc_path: "docs/deploy/grafana-audit-object-store.md",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_ship_key: "LERTIVAINT_GRAFANA_AUDIT_OBJECT_STORE",
    }
}
