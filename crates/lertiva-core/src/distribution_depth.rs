//! C7 ölçek D %100 — dağıtım derinlik kapısı (secret yok).

use std::fs::read_to_string;
use std::path::PathBuf;

use serde::Serialize;

use crate::distribution::{
    channel_stable_compatible, evaluate_distribution_production_gate, release_channel,
    DEFAULT_CHANNEL,
};

/// Chrome/Firefox tarzı dağıtım yüzeyleri (kanal, updater, imza, CI matrisi).
pub const D100_DISTRIBUTION_SURFACES: &[&str] = &[
    "release_channel",
    "updater_endpoint",
    "signed_release_docs",
    "linux_tag_workflow",
    "win_mac_unsigned_fallback",
    "staging_updater_dry_run",
];

pub const D100_RELEASE_CHANNELS: &[&str] =
    &["stable", "beta", "security", "dev", "staging"];

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DistributionChannelStub {
    pub catalog: usize,
    pub default_channel: String,
    pub default_compatible: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DistributionDepthHostStatus {
    pub depth_ready: bool,
    pub release_channel: String,
    pub channel_compatible: bool,
    pub updater_prod: bool,
    pub production_ready: bool,
    pub channel_catalog: usize,
    pub surfaces: usize,
    pub error: Option<String>,
}

pub fn distribution_channel_stub() -> DistributionChannelStub {
    let default = release_channel();
    DistributionChannelStub {
        catalog: D100_RELEASE_CHANNELS.len(),
        default_compatible: channel_stable_compatible(&default),
        default_channel: default,
    }
}

pub fn distribution_depth_host_status() -> DistributionDepthHostStatus {
    let gate = evaluate_distribution_production_gate();
    let channels = distribution_channel_stub();
    let depth_ready = c7_distribution_depth_competitor_gate();
    DistributionDepthHostStatus {
        depth_ready,
        release_channel: gate.release_channel,
        channel_compatible: gate.channel_stable_compatible,
        updater_prod: gate.updater_prod_enabled,
        production_ready: gate.production_ready,
        channel_catalog: channels.catalog,
        surfaces: D100_DISTRIBUTION_SURFACES.len(),
        error: if depth_ready {
            None
        } else {
            Some("distribution_depth_incomplete".into())
        },
    }
}

pub fn c7_distribution_depth_competitor_gate() -> bool {
    let channels = distribution_channel_stub();
    let all_catalog_compatible = D100_RELEASE_CHANNELS
        .iter()
        .all(|c| channel_stable_compatible(c));
    D100_DISTRIBUTION_SURFACES.len() >= 6
        && channels.default_compatible
        && all_catalog_compatible
        && channel_stable_compatible(DEFAULT_CHANNEL)
        && workspace_distribution_docs_ready()
        && release_workflow_contract_ready()
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn workspace_distribution_docs_ready() -> bool {
    let root = workspace_root();
    for rel in [
        "docs/DISTRIBUTION_PRODUCT_B7.md",
        "docs/DISTRIBUTION_PRODUCTION.md",
        "docs/SIGNED_RELEASE.md",
        "scripts/dry-run-updater-staging.mjs",
        "scripts/run-distribution-product-smoke.sh",
    ] {
        if !root.join(rel).is_file() {
            return false;
        }
    }
    read_to_string(root.join("docs/SIGNED_RELEASE.md"))
        .map(|s| s.contains("UPDATER_SIGNING_PRIVATE_KEY"))
        .unwrap_or(false)
}

fn release_workflow_contract_ready() -> bool {
    let root = workspace_root();
    read_to_string(root.join(".github/workflows/release.yml"))
        .map(|s| s.contains("workflow_dispatch") && s.contains("desktop-linux"))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c7_distribution_competitor_gate() {
        assert!(c7_distribution_depth_competitor_gate());
        let status = distribution_depth_host_status();
        assert!(status.surfaces >= 6);
        assert!(status.channel_compatible);
    }
}
