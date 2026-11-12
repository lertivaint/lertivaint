//! GitHub PAT scope audit for branch-protection live API (spike).

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GithubPatScopeAuditStatus {
    pub audit_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub required_scopes: &'static [&'static str],
    pub env_audit_key: &'static str,
}

pub fn github_pat_scope_audit_enabled() -> bool {
    std::env::var("LERTIVAINT_GITHUB_PAT_SCOPE_AUDIT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn github_pat_scope_audit_status() -> GithubPatScopeAuditStatus {
    GithubPatScopeAuditStatus {
        audit_script: "scripts/audit-github-pat-scope.mjs",
        verify_script: "scripts/verify-github-pat-scope-audit.mjs",
        doc_path: "docs/deploy/github-pat-scope-audit.md",
        required_scopes: &["repo", "admin:repo_hook"],
        env_audit_key: "LERTIVAINT_GITHUB_PAT_SCOPE_AUDIT",
    }
}
