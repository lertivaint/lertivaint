//! E8 — Security Development Lifecycle prod gate (strict env for release operators).

#[path = "sdl_depth.rs"]
mod sdl_depth;

pub use sdl_depth::{
    c8_sdl_depth_competitor_gate, sdl_depth_host_status, sdl_pillar_stub, SdlDepthHostStatus,
    SdlPillarStub, D100_SDL_ENV_PILLARS, D100_SDL_SURFACES,
};

use serde::Serialize;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct SdlProductionGate {
    pub audit_strict: bool,
    pub deny_strict: bool,
    pub threat_review_recorded: bool,
    pub bounty_sla_acknowledged: bool,
    pub production_ready: bool,
}

pub fn audit_strict_enabled() -> bool {
    std::env::var("LERTIVAINT_CARGO_AUDIT_STRICT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn deny_strict_enabled() -> bool {
    std::env::var("LERTIVAINT_CARGO_DENY_STRICT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn threat_review_stamp() -> Option<String> {
    std::env::var("LERTIVAINT_THREAT_REVIEW_STAMP")
        .ok()
        .filter(|s| !s.is_empty())
}

pub fn bounty_sla_acknowledged() -> bool {
    std::env::var("LERTIVAINT_BOUNTY_SLA_ACK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn evaluate_sdl_production_gate() -> SdlProductionGate {
    let audit_strict = audit_strict_enabled();
    let deny_strict = deny_strict_enabled();
    let threat_review_recorded = threat_review_stamp().is_some();
    let bounty_sla_acknowledged = bounty_sla_acknowledged();
    let strict_ops = audit_strict || deny_strict;
    let production_ready = if strict_ops {
        audit_strict && deny_strict && threat_review_recorded && bounty_sla_acknowledged
    } else {
        false
    };
    SdlProductionGate {
        audit_strict,
        deny_strict,
        threat_review_recorded,
        bounty_sla_acknowledged,
        production_ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::ENV_LOCK;

    fn clear_sdl_env() {
        for key in [
            "LERTIVAINT_CARGO_AUDIT_STRICT",
            "LERTIVAINT_CARGO_DENY_STRICT",
            "LERTIVAINT_THREAT_REVIEW_STAMP",
            "LERTIVAINT_BOUNTY_SLA_ACK",
        ] {
            std::env::remove_var(key);
        }
    }

    #[test]
    fn prod_gate_when_strict_env_set() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_sdl_env();
        std::env::set_var("LERTIVAINT_CARGO_AUDIT_STRICT", "1");
        std::env::set_var("LERTIVAINT_CARGO_DENY_STRICT", "1");
        std::env::set_var("LERTIVAINT_THREAT_REVIEW_STAMP", "2026-11-12");
        std::env::set_var("LERTIVAINT_BOUNTY_SLA_ACK", "1");
        let gate = evaluate_sdl_production_gate();
        assert!(gate.production_ready);
        clear_sdl_env();
    }

    #[test]
    fn b8_default_env_not_production_ready() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_sdl_env();
        let gate = evaluate_sdl_production_gate();
        assert!(!gate.production_ready);
        clear_sdl_env();
    }

    #[test]
    fn not_ready_without_threat_stamp() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_sdl_env();
        std::env::set_var("LERTIVAINT_CARGO_AUDIT_STRICT", "1");
        std::env::set_var("LERTIVAINT_CARGO_DENY_STRICT", "1");
        std::env::set_var("LERTIVAINT_BOUNTY_SLA_ACK", "1");
        let gate = evaluate_sdl_production_gate();
        assert!(!gate.production_ready);
        clear_sdl_env();
    }
}
