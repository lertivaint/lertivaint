//! GitHub branch protection API apply spike (dry-run by default).

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GithubBranchProtectionApiStatus {
    pub apply_script: &'static str,
    pub verify_script: &'static str,
    pub link_manifest: &'static str,
    pub env_apply_key: &'static str,
}

pub fn github_branch_protection_api_status() -> GithubBranchProtectionApiStatus {
    GithubBranchProtectionApiStatus {
        apply_script: "scripts/apply-github-branch-protection.mjs",
        verify_script: "scripts/verify-github-branch-protection-api.mjs",
        link_manifest: "docs/deploy/branch-protection-environment-link.json",
        env_apply_key: "LERTIVAINT_GITHUB_BRANCH_PROTECT_APPLY",
    }
}

pub fn github_branch_protect_apply_enabled() -> bool {
    std::env::var("LERTIVAINT_GITHUB_BRANCH_PROTECT_APPLY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}
