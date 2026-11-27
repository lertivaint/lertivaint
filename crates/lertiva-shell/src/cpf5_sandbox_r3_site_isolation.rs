//! CPF-5 program R3 — iki origin site isolation saha (multi-tab + `active_site_slots`).

use serde::{Deserialize, Serialize};

pub const CPF5_SANDBOX_R3_SITE_FIELD_CONTRACT: &str = "cpf5-sandbox-r3-site-field-v1";
pub const CPF5_SANDBOX_R3_MIN_ACTIVE_SITE_SLOTS: usize = 2;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxR3SiteIsolationFixture {
    pub contract: String,
    pub mac_field_smoke_script: bool,
    pub mock_smoke_script: bool,
    pub operator_record_json: bool,
    pub process_model_gate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxR3SiteIsolationStatus {
    pub contract: String,
    pub mac_field_smoke_script_ready: bool,
    pub mock_smoke_script_ready: bool,
    pub operator_record_ready: bool,
    pub process_model_gate_ready: bool,
    pub min_active_site_slots: usize,
}

fn mac_field_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf5-site-isolation-smoke.sh"
    ));
    SCRIPT.contains(CPF5_SANDBOX_R3_SITE_FIELD_CONTRACT)
        && SCRIPT.contains("cpf5-site-isolation-smoke-last.json")
        && SCRIPT.contains("cpf5-sandbox-r3-multi-tab-assert.mjs")
}

fn mock_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/cpf5-sandbox-r3-site-isolation-mock-smoke.mjs"
    ));
    SCRIPT.contains(CPF5_SANDBOX_R3_SITE_FIELD_CONTRACT)
        && SCRIPT.contains("site_per_process")
        && SCRIPT.contains("site_per_process_status_tracks_supervisor")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF5_SANDBOX_100.md"
    ));
    DOC.contains("mac-explorer-cpf5-site-isolation-smoke.sh")
        && DOC.contains("verify-cpf5-sandbox-r3-site-isolation-field.mjs")
}

fn process_model_gate_ready() -> bool {
    lertiva_core::process_model::site_per_process_model_ready()
}

pub fn cpf5_sandbox_r3_site_isolation_fixture() -> Option<Cpf5SandboxR3SiteIsolationFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5-sandbox-r3-site-isolation-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf5_sandbox_r3_site_isolation_status() -> Cpf5SandboxR3SiteIsolationStatus {
    let fixture = cpf5_sandbox_r3_site_isolation_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5_SANDBOX_R3_SITE_FIELD_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf5SandboxR3SiteIsolationFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf5SandboxR3SiteIsolationStatus {
        contract,
        mac_field_smoke_script_ready: ready(|f| f.mac_field_smoke_script)
            && mac_field_smoke_script_ready(),
        mock_smoke_script_ready: ready(|f| f.mock_smoke_script) && mock_smoke_script_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        process_model_gate_ready: ready(|f| f.process_model_gate) && process_model_gate_ready(),
        min_active_site_slots: CPF5_SANDBOX_R3_MIN_ACTIVE_SITE_SLOTS,
    }
}

pub fn cpf5_sandbox_r3_site_isolation_field_ready() -> bool {
    let st = cpf5_sandbox_r3_site_isolation_status();
    cpf5_sandbox_r3_site_isolation_fixture()
        .is_some_and(|f| f.contract == CPF5_SANDBOX_R3_SITE_FIELD_CONTRACT)
        && st.mac_field_smoke_script_ready
        && st.mock_smoke_script_ready
        && st.operator_record_ready
        && st.process_model_gate_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5_sandbox_r3_fixture_parses() {
        let f = cpf5_sandbox_r3_site_isolation_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5_SANDBOX_R3_SITE_FIELD_CONTRACT);
    }

    #[test]
    fn cpf5_sandbox_r3_field_gate() {
        assert!(cpf5_sandbox_r3_site_isolation_field_ready());
    }
}
