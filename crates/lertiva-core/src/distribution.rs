//! E7 — dağıtım kanalı ve updater prod gate (runtime env).

#[path = "distribution_depth.rs"]
mod distribution_depth;

pub use distribution_depth::{
    c7_distribution_depth_competitor_gate, distribution_channel_stub,
    distribution_depth_host_status, D100_DISTRIBUTION_SURFACES, D100_RELEASE_CHANNELS,
    DistributionChannelStub, DistributionDepthHostStatus,
};

use serde::Serialize;

pub const DEFAULT_CHANNEL: &str = "stable";

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DistributionProductionGate {
    pub release_channel: String,
    pub channel_stable_compatible: bool,
    pub updater_prod_enabled: bool,
    pub production_ready: bool,
}

pub fn release_channel() -> String {
    std::env::var("LERTIVAINT_RELEASE_CHANNEL").unwrap_or_else(|_| DEFAULT_CHANNEL.into())
}

pub fn updater_prod_enabled() -> bool {
    std::env::var("LERTIVAINT_UPDATER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
        && std::env::var("LERTIVAINT_UPDATER_ENDPOINT")
            .ok()
            .filter(|s| !s.is_empty())
            .is_some()
}

pub fn channel_stable_compatible(channel: &str) -> bool {
    matches!(channel, "stable" | "beta" | "security" | "dev" | "staging")
        || (channel.starts_with('v')
            && channel
                .trim_start_matches('v')
                .split('.')
                .filter(|p| !p.is_empty())
                .count()
                >= 2)
}

pub fn evaluate_distribution_production_gate() -> DistributionProductionGate {
    let release_channel = release_channel();
    let channel_stable_compatible = channel_stable_compatible(&release_channel);
    let updater_prod_enabled = updater_prod_enabled();
    let production_ready = channel_stable_compatible && updater_prod_enabled;
    DistributionProductionGate {
        release_channel,
        channel_stable_compatible,
        updater_prod_enabled,
        production_ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::ENV_LOCK;

    #[test]
    fn prod_gate_when_channel_and_updater_set() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_RELEASE_CHANNEL", "stable");
        std::env::set_var("LERTIVAINT_UPDATER", "1");
        std::env::set_var(
            "LERTIVAINT_UPDATER_ENDPOINT",
            "https://releases.example/updater.json",
        );
        let gate = evaluate_distribution_production_gate();
        assert!(gate.production_ready);
        std::env::remove_var("LERTIVAINT_RELEASE_CHANNEL");
        std::env::remove_var("LERTIVAINT_UPDATER");
        std::env::remove_var("LERTIVAINT_UPDATER_ENDPOINT");
    }

    #[test]
    fn semver_tag_channel_accepted() {
        assert!(channel_stable_compatible("v1.2.3"));
    }

    /// B7 — staging kanalı updater dry-run ile uyumlu.
    #[test]
    fn b7_staging_channel_and_updater_dry_run() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_RELEASE_CHANNEL", "staging");
        std::env::set_var("LERTIVAINT_UPDATER", "1");
        std::env::set_var(
            "LERTIVAINT_UPDATER_ENDPOINT",
            "https://releases.example/staging/updater.json",
        );
        let gate = evaluate_distribution_production_gate();
        assert!(gate.production_ready);
        assert_eq!(gate.release_channel, "staging");
        std::env::remove_var("LERTIVAINT_RELEASE_CHANNEL");
        std::env::remove_var("LERTIVAINT_UPDATER");
        std::env::remove_var("LERTIVAINT_UPDATER_ENDPOINT");
    }

    #[test]
    fn b7_linux_tag_channel_documented() {
        assert!(channel_stable_compatible("v0.1.0"));
        let doc = include_str!("../../../docs/DISTRIBUTION_PRODUCT_B7.md");
        assert!(doc.contains("desktop-linux"));
        assert!(doc.contains("workflow_dispatch"));
    }
}
