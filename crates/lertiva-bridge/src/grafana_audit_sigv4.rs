//! SigV4 PUT path for Grafana audit object upload (spike).

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditSigv4PutStatus {
    pub put_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub env_put_key: &'static str,
}

pub fn grafana_audit_sigv4_put_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_SIGV4_PUT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_sigv4_put_status() -> GrafanaAuditSigv4PutStatus {
    GrafanaAuditSigv4PutStatus {
        put_script: "scripts/put-grafana-audit-sigv4.mjs",
        verify_script: "scripts/verify-grafana-audit-sigv4-put.mjs",
        doc_path: "docs/deploy/grafana-audit-sigv4-put.md",
        env_put_key: "LERTIVAINT_GRAFANA_AUDIT_SIGV4_PUT",
    }
}
