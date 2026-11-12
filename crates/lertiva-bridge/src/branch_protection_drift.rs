//! Branch protection drift detection (manifest vs GitHub API spike).

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchProtectionDriftStatus {
    pub detect_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub link_manifest: &'static str,
    pub env_detect_key: &'static str,
}

pub fn branch_protection_drift_detect_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_protection_drift_status() -> BranchProtectionDriftStatus {
    BranchProtectionDriftStatus {
        detect_script: "scripts/detect-branch-protection-drift.mjs",
        verify_script: "scripts/verify-branch-protection-drift.mjs",
        doc_path: "docs/deploy/branch-protection-drift.md",
        link_manifest: "docs/deploy/branch-protection-environment-link.json",
        env_detect_key: "LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT",
    }
}
