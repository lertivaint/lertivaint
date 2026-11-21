//! CPF-5R-4 — SDL üretim gate’i sandbox parity yüzeyinde (E8/B8).

use lertiva_core::sdl::evaluate_sdl_production_gate;
use serde::{Deserialize, Serialize};

pub const CPF5R4_SDL_RELEASE_CONTRACT: &str = "cpf5r4-sdl-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5R4SdlReleaseFixture {
    pub contract: String,
    pub sdl_production_gate: bool,
    pub verify_e8_script: bool,
    pub sandbox_settings_surface: bool,
    pub threat_model_doc: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5R4SdlReleaseStatus {
    pub contract: String,
    pub sdl_production_gate_ready: bool,
    pub verify_e8_script_ready: bool,
    pub sandbox_settings_surface_ready: bool,
    pub threat_model_doc_ready: bool,
    pub sdl_audit_strict: bool,
    pub sdl_deny_strict: bool,
    pub sdl_threat_review_recorded: bool,
    pub sdl_bounty_sla_acknowledged: bool,
    pub sdl_production_ready: bool,
}

fn verify_e8_script_present() -> bool {
    const SDL_DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SDL_PRODUCTION.md"
    ));
    SDL_DOC.contains("verify-e8-sdl.mjs") && SDL_DOC.contains("sdl_production_gate")
}

fn threat_model_doc_ready() -> bool {
    const THREAT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/threat-models/v2-desktop-production.md"
    ));
    THREAT.contains("SDL") || THREAT.contains("threat")
}

pub fn cpf5r4_sdl_release_fixture() -> Option<Cpf5R4SdlReleaseFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5r4-sdl-release-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf5r4_sdl_release_status() -> Cpf5R4SdlReleaseStatus {
    let fixture = cpf5r4_sdl_release_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5R4_SDL_RELEASE_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf5R4SdlReleaseFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let gate = evaluate_sdl_production_gate();
    Cpf5R4SdlReleaseStatus {
        contract,
        sdl_production_gate_ready: ready(|f| f.sdl_production_gate),
        verify_e8_script_ready: ready(|f| f.verify_e8_script) && verify_e8_script_present(),
        sandbox_settings_surface_ready: ready(|f| f.sandbox_settings_surface),
        threat_model_doc_ready: ready(|f| f.threat_model_doc) && threat_model_doc_ready(),
        sdl_audit_strict: gate.audit_strict,
        sdl_deny_strict: gate.deny_strict,
        sdl_threat_review_recorded: gate.threat_review_recorded,
        sdl_bounty_sla_acknowledged: gate.bounty_sla_acknowledged,
        sdl_production_ready: gate.production_ready,
    }
}

pub fn cpf5r4_competitor_contract_ready() -> bool {
    let st = cpf5r4_sdl_release_status();
    cpf5r4_sdl_release_fixture().is_some_and(|f| f.contract == CPF5R4_SDL_RELEASE_CONTRACT)
        && st.sdl_production_gate_ready
        && st.verify_e8_script_ready
        && st.sandbox_settings_surface_ready
        && st.threat_model_doc_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5r4_fixture_parses() {
        let f = cpf5r4_sdl_release_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5R4_SDL_RELEASE_CONTRACT);
    }

    #[test]
    fn cpf5r4_competitor_contract_gate() {
        assert!(cpf5r4_competitor_contract_ready());
    }
}
