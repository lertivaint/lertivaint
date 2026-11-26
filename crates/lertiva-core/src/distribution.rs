//! E7 — dağıtım kanalı ve updater prod gate (runtime env).

use serde::Serialize;

use crate::sandbox;

const DEFAULT_CHANNEL: &str = "stable";
pub const PRODUCT_CHANNEL_LABEL_PREMIUM: &str = "Premium";
pub const PRODUCT_CHANNEL_LABEL_UNSIGNED_BETA: &str = "Beta (unsigned)";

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

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ReleaseIdentity {
    pub release_channel: String,
    pub product_channel_label: String,
    pub macos_codesign_kind: String,
    pub unsigned_daily_driver: bool,
}

#[cfg(target_os = "macos")]
fn macos_codesign_kind_for_current_exe() -> &'static str {
    use std::process::Command;
    let Ok(exe) = std::env::current_exe() else {
        return "unknown";
    };
    let Some(exe_str) = exe.to_str() else {
        return "unknown";
    };
    let Ok(out) = Command::new("codesign")
        .args(["-dv", "--verbose=2", exe_str])
        .output()
    else {
        return "unknown";
    };
    let text = String::from_utf8_lossy(&out.stderr);
    if text.contains("Signature=adhoc") || text.contains("code object is not signed") {
        "adhoc"
    } else if text.contains("Signature=") {
        "signed"
    } else {
        "unknown"
    }
}

#[cfg(not(target_os = "macos"))]
fn macos_codesign_kind_for_current_exe() -> &'static str {
    "not_applicable"
}

fn effective_release_channel(macos_codesign_kind: &str, unsigned_daily_driver: bool) -> String {
    let explicit = release_channel();
    if explicit != DEFAULT_CHANNEL {
        return explicit;
    }
    if unsigned_daily_driver || macos_codesign_kind == "adhoc" {
        return "beta".into();
    }
    explicit
}

pub fn product_channel_label(
    release_channel: &str,
    macos_codesign_kind: &str,
    unsigned_daily_driver: bool,
) -> String {
    if unsigned_daily_driver || macos_codesign_kind == "adhoc" {
        return PRODUCT_CHANNEL_LABEL_UNSIGNED_BETA.to_string();
    }
    if release_channel.eq_ignore_ascii_case("stable") {
        return PRODUCT_CHANNEL_LABEL_PREMIUM.to_string();
    }
    let mut ch = release_channel.to_string();
    if let Some(first) = ch.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    ch
}

pub fn evaluate_release_identity() -> ReleaseIdentity {
    let unsigned_daily_driver = sandbox::macos_embedded_unsigned_daily_driver_active();
    let macos_codesign_kind = macos_codesign_kind_for_current_exe().to_string();
    let release_channel =
        effective_release_channel(&macos_codesign_kind, unsigned_daily_driver);
    let product_channel_label = product_channel_label(
        &release_channel,
        &macos_codesign_kind,
        unsigned_daily_driver,
    );
    ReleaseIdentity {
        release_channel,
        product_channel_label,
        macos_codesign_kind,
        unsigned_daily_driver,
    }
}

pub fn evaluate_distribution_production_gate() -> DistributionProductionGate {
    let release_channel = evaluate_release_identity().release_channel;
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

    #[test]
    fn release_identity_unsigned_daily_driver_label() {
        assert_eq!(
            product_channel_label("stable", "adhoc", true),
            PRODUCT_CHANNEL_LABEL_UNSIGNED_BETA
        );
        assert_eq!(
            product_channel_label("beta", "signed", true),
            PRODUCT_CHANNEL_LABEL_UNSIGNED_BETA
        );
    }

    #[test]
    fn release_identity_signed_stable_premium() {
        assert_eq!(
            product_channel_label("stable", "signed", false),
            PRODUCT_CHANNEL_LABEL_PREMIUM
        );
    }

    #[test]
    fn evaluate_release_identity_smoke() {
        let id = evaluate_release_identity();
        assert!(!id.product_channel_label.is_empty());
        assert!(!id.release_channel.is_empty());
    }
}
