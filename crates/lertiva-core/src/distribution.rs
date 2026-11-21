//! E7 — dağıtım kanalı ve updater prod gate (runtime env).

use serde::Serialize;

const DEFAULT_CHANNEL: &str = "stable";

const CPF10_UPDATER_FIXTURE_JSON: &str =
    include_str!("../../../testdata/distribution/cpf10-updater-fixture.json");

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cpf10UpdaterFixture {
    pub prod_channel: String,
    pub prod_origin: String,
    pub updater_manifest_path: String,
    pub release_workflow: String,
}

pub fn cpf10_updater_fixture() -> Option<Cpf10UpdaterFixture> {
    let v: serde_json::Value = serde_json::from_str(CPF10_UPDATER_FIXTURE_JSON).ok()?;
    Some(Cpf10UpdaterFixture {
        prod_channel: v.get("prod_channel")?.as_str()?.to_string(),
        prod_origin: v.get("prod_origin")?.as_str()?.to_string(),
        updater_manifest_path: v.get("updater_manifest_path")?.as_str()?.to_string(),
        release_workflow: v.get("release_workflow")?.as_str()?.to_string(),
    })
}

pub fn cpf10_prod_origin_matches_vitrin() -> bool {
    cpf10_updater_fixture().is_some_and(|f| {
        f.prod_origin.eq_ignore_ascii_case("https://lertivault.xyz")
            && !f.updater_manifest_path.is_empty()
    })
}

pub fn cpf10_release_matrix_documented() -> bool {
    let doc = include_str!("../../../docs/DISTRIBUTION_PRODUCT_B7.md");
    doc.contains("desktop-macos")
        && doc.contains("desktop-windows")
        && doc.contains("desktop-linux")
}

pub fn cpf10_distribution_contract_ready() -> bool {
    cpf10_prod_origin_matches_vitrin()
        && cpf10_release_matrix_documented()
        && channel_stable_compatible(DEFAULT_CHANNEL)
}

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

    #[test]
    fn cpf10_updater_fixture_parses() {
        let fx = cpf10_updater_fixture().expect("fixture");
        assert_eq!(fx.prod_channel, "stable");
        assert!(cpf10_prod_origin_matches_vitrin());
        assert!(cpf10_distribution_contract_ready());
    }
}
