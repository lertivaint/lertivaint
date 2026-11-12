//! Branch protection rules linked to GitHub environment protection (doc spike).

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchProtectionEnvironmentLink {
    pub doc_path: &'static str,
    pub link_manifest: &'static str,
    pub environment_rules_path: &'static str,
    pub verify_script: &'static str,
}

pub fn branch_protection_environment_link() -> BranchProtectionEnvironmentLink {
    BranchProtectionEnvironmentLink {
        doc_path: "docs/deploy/branch-protection-environment-link.md",
        link_manifest: "docs/deploy/branch-protection-environment-link.json",
        environment_rules_path: "docs/deploy/environment-protection-rules.json",
        verify_script: "scripts/verify-branch-protection-environment-link.mjs",
    }
}
