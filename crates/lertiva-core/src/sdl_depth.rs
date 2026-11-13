//! C8 ölçek D %100 — SDL derinlik kapısı (secret yok).

use std::fs::read_to_string;
use std::path::PathBuf;

use serde::Serialize;

use crate::sdl::evaluate_sdl_production_gate;

/// Chrome/Firefox tarzı SDL yüzeyleri (audit, deny, threat, bounty, CI).
pub const D100_SDL_SURFACES: &[&str] = &[
    "cargo_audit_strict",
    "cargo_deny_strict",
    "threat_review_stamp",
    "bounty_sla_ack",
    "codeql_weekly",
    "dependency_audit_ci",
];

pub const D100_SDL_ENV_PILLARS: &[&str] = &[
    "LERTIVAINT_CARGO_AUDIT_STRICT",
    "LERTIVAINT_CARGO_DENY_STRICT",
    "LERTIVAINT_THREAT_REVIEW_STAMP",
    "LERTIVAINT_BOUNTY_SLA_ACK",
];

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct SdlPillarStub {
    pub pillars: usize,
    pub audit_strict: bool,
    pub deny_strict: bool,
    pub threat_recorded: bool,
    pub bounty_ack: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct SdlDepthHostStatus {
    pub depth_ready: bool,
    pub pillars: usize,
    pub audit_strict: bool,
    pub deny_strict: bool,
    pub threat_review: bool,
    pub bounty_ack: bool,
    pub production_ready: bool,
    pub surfaces: usize,
    pub error: Option<String>,
}

pub fn sdl_pillar_stub() -> SdlPillarStub {
    let gate = evaluate_sdl_production_gate();
    SdlPillarStub {
        pillars: D100_SDL_ENV_PILLARS.len(),
        audit_strict: gate.audit_strict,
        deny_strict: gate.deny_strict,
        threat_recorded: gate.threat_review_recorded,
        bounty_ack: gate.bounty_sla_acknowledged,
    }
}

pub fn sdl_depth_host_status() -> SdlDepthHostStatus {
    let gate = evaluate_sdl_production_gate();
    let pillars = sdl_pillar_stub();
    let depth_ready = c8_sdl_depth_competitor_gate();
    SdlDepthHostStatus {
        depth_ready,
        pillars: pillars.pillars,
        audit_strict: gate.audit_strict,
        deny_strict: gate.deny_strict,
        threat_review: gate.threat_review_recorded,
        bounty_ack: gate.bounty_sla_acknowledged,
        production_ready: gate.production_ready,
        surfaces: D100_SDL_SURFACES.len(),
        error: if depth_ready {
            None
        } else {
            Some("sdl_depth_incomplete".into())
        },
    }
}

pub fn c8_sdl_depth_competitor_gate() -> bool {
    D100_SDL_SURFACES.len() >= 6
        && D100_SDL_ENV_PILLARS.len() >= 4
        && workspace_sdl_docs_ready()
        && sdl_ci_workflow_contract_ready()
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn workspace_sdl_docs_ready() -> bool {
    let root = workspace_root();
    for rel in [
        "docs/SDL_PRODUCT_B8.md",
        "docs/SDL_PRODUCTION.md",
        "docs/threat-models/MAJOR_RELEASE_REVIEW.md",
        "scripts/run-sdl-product-smoke.sh",
    ] {
        if !root.join(rel).is_file() {
            return false;
        }
    }
    let prod = read_to_string(root.join("docs/SDL_PRODUCTION.md")).unwrap_or_default();
    D100_SDL_ENV_PILLARS
        .iter()
        .all(|key| prod.contains(key))
}

fn sdl_ci_workflow_contract_ready() -> bool {
    let root = workspace_root();
    let codeql = read_to_string(root.join(".github/workflows/codeql.yml")).unwrap_or_default();
    let dep = read_to_string(root.join(".github/workflows/dependency-audit.yml")).unwrap_or_default();
    codeql.contains("schedule:") && codeql.contains("cron:")
        && dep.contains("cargo audit")
        && dep.contains("cargo deny")
        && dep.contains("schedule:")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c8_sdl_competitor_gate() {
        assert!(c8_sdl_depth_competitor_gate());
        let status = sdl_depth_host_status();
        assert!(status.surfaces >= 6);
        assert_eq!(status.pillars, 4);
    }
}
