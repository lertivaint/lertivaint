//! Presigned GET for Grafana audit object (compliance read spike).

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditPresignGetStatus {
    pub presign_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub object_key: &'static str,
    pub env_presign_key: &'static str,
}

pub fn grafana_audit_presign_get_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_PRESIGN_GET")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_presign_get_status() -> GrafanaAuditPresignGetStatus {
    GrafanaAuditPresignGetStatus {
        presign_script: "scripts/presign-get-grafana-audit.mjs",
        verify_script: "scripts/verify-grafana-audit-presign-get.mjs",
        doc_path: "docs/deploy/grafana-audit-presign-get.md",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_presign_key: "LERTIVAINT_GRAFANA_AUDIT_PRESIGN_GET",
    }
}
