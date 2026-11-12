//! Multipart upload for large compliance audit payloads.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditMultipartUploadStatus {
    pub upload_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_upload_key: &'static str,
}

pub fn grafana_audit_multipart_upload_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_MULTIPART_UPLOAD")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_multipart_upload_status() -> GrafanaAuditMultipartUploadStatus {
    GrafanaAuditMultipartUploadStatus {
        upload_script: "scripts/upload-grafana-audit-multipart.mjs",
        verify_script: "scripts/verify-grafana-audit-multipart-upload.mjs",
        doc_path: "docs/deploy/grafana-audit-multipart-upload.md",
        example_path: "docs/deploy/grafana-audit-multipart-upload.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_upload_key: "LERTIVAINT_GRAFANA_AUDIT_MULTIPART_UPLOAD",
    }
}
