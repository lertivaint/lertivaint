//! Bucket policy lock denying deletes on compliance audit prefix.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditBucketPolicyLockStatus {
    pub apply_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_prefix: &'static str,
    pub env_policy_key: &'static str,
}

pub fn grafana_audit_bucket_policy_lock_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_BUCKET_POLICY_LOCK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_bucket_policy_lock_status() -> GrafanaAuditBucketPolicyLockStatus {
    GrafanaAuditBucketPolicyLockStatus {
        apply_script: "scripts/apply-grafana-audit-bucket-policy-lock.mjs",
        verify_script: "scripts/verify-grafana-audit-bucket-policy-lock.mjs",
        doc_path: "docs/deploy/grafana-audit-bucket-policy-lock.md",
        example_path: "docs/deploy/grafana-audit-bucket-policy-lock.example.json",
        object_prefix: "compliance/grafana-apply-audit",
        env_policy_key: "LERTIVAINT_GRAFANA_AUDIT_BUCKET_POLICY_LOCK",
    }
}
