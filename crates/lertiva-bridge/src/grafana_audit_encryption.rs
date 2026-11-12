//! Default SSE-KMS encryption on compliance audit bucket uploads.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditEncryptionDefaultStatus {
    pub apply_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub encryption_mode: &'static str,
    pub env_encryption_key: &'static str,
}

pub fn grafana_audit_encryption_default_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_ENCRYPTION_DEFAULT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_encryption_default_status() -> GrafanaAuditEncryptionDefaultStatus {
    GrafanaAuditEncryptionDefaultStatus {
        apply_script: "scripts/apply-grafana-audit-encryption-default.mjs",
        verify_script: "scripts/verify-grafana-audit-encryption-default.mjs",
        doc_path: "docs/deploy/grafana-audit-encryption-default.md",
        example_path: "docs/deploy/grafana-audit-encryption-default.example.json",
        encryption_mode: "aws:kms",
        env_encryption_key: "LERTIVAINT_GRAFANA_AUDIT_ENCRYPTION_DEFAULT",
    }
}
