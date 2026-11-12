//! Slack incoming webhook when branch protection drift is detected.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftSlackWebhookStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_webhook_key: &'static str,
}

pub fn branch_drift_slack_webhook_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_SLACK_WEBHOOK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_slack_webhook_status() -> BranchDriftSlackWebhookStatus {
    BranchDriftSlackWebhookStatus {
        notify_script: "scripts/notify-branch-drift-slack.mjs",
        verify_script: "scripts/verify-branch-drift-slack-webhook.mjs",
        example_path: "docs/deploy/branch-drift-slack-webhook.example.json",
        doc_path: "docs/deploy/branch-drift-slack-webhook.md",
        env_webhook_key: "LERTIVAINT_BRANCH_DRIFT_SLACK_WEBHOOK",
    }
}
