//! PagerDuty Events v2 route when branch protection drift is detected.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftPagerDutyStatus {
    pub route_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_route_key: &'static str,
}

pub fn branch_drift_pagerduty_route_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_ROUTE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_pagerduty_status() -> BranchDriftPagerDutyStatus {
    BranchDriftPagerDutyStatus {
        route_script: "scripts/route-branch-drift-pagerduty.mjs",
        verify_script: "scripts/verify-branch-drift-pagerduty.mjs",
        example_path: "docs/deploy/branch-drift-pagerduty.example.json",
        doc_path: "docs/deploy/branch-drift-pagerduty.md",
        env_route_key: "LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_ROUTE",
    }
}
