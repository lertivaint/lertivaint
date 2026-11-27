//! CPF-5 program R5 — kademeli macOS seatbelt (`LERTIVAINT_MACOS_SEATBELT_RENDERER=1`).

use lertiva_core::macos_seatbelt::macos_seatbelt_renderer_product_ready;
use serde::{Deserialize, Serialize};

pub const CPF5_SANDBOX_R5_SEATBELT_FIELD_CONTRACT: &str = "cpf5-sandbox-r5-seatbelt-field-v1";
pub const CPF5_SEATBELT_OPTIN_ENV: &str = "LERTIVAINT_MACOS_SEATBELT_RENDERER";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxR5SeatbeltFixture {
    pub contract: String,
    pub mac_field_smoke_script: bool,
    pub mock_smoke_script: bool,
    pub operator_record_json: bool,
    pub seatbelt_profile_gate: bool,
    pub optin_env_documented: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxR5SeatbeltStatus {
    pub contract: String,
    pub mac_field_smoke_script_ready: bool,
    pub mock_smoke_script_ready: bool,
    pub operator_record_ready: bool,
    pub seatbelt_profile_gate_ready: bool,
    pub optin_env_documented_ready: bool,
    pub seatbelt_optin_env: String,
}

fn mac_field_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf5-seatbelt-field-smoke.sh"
    ));
    SCRIPT.contains(CPF5_SANDBOX_R5_SEATBELT_FIELD_CONTRACT)
        && SCRIPT.contains("cpf5-seatbelt-smoke-last.json")
        && SCRIPT.contains(CPF5_SEATBELT_OPTIN_ENV)
}

fn mock_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/cpf5-sandbox-r5-seatbelt-mock-smoke.mjs"
    ));
    SCRIPT.contains(CPF5_SANDBOX_R5_SEATBELT_FIELD_CONTRACT)
        && SCRIPT.contains("ud51_seatbelt_profile_contract")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF5_SANDBOX_100.md"
    ));
    DOC.contains("mac-explorer-cpf5-seatbelt-field-smoke.sh")
        && DOC.contains("verify-cpf5-sandbox-r5-seatbelt-field.mjs")
        && DOC.contains(CPF5_SEATBELT_OPTIN_ENV)
}

fn optin_env_documented() -> bool {
    const ROADMAP: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SANDBOX_PLATFORM_ROADMAP.md"
    ));
    const SEATBELT_RS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-core/src/macos_seatbelt.rs"
    ));
    ROADMAP.contains(CPF5_SEATBELT_OPTIN_ENV)
        && ROADMAP.contains("macos-renderer-seatbelt.sb")
        && SEATBELT_RS.contains("try_apply_macos_renderer_seatbelt")
}

pub fn cpf5_sandbox_r5_seatbelt_fixture() -> Option<Cpf5SandboxR5SeatbeltFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5-sandbox-r5-seatbelt-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf5_sandbox_r5_seatbelt_status() -> Cpf5SandboxR5SeatbeltStatus {
    let fixture = cpf5_sandbox_r5_seatbelt_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5_SANDBOX_R5_SEATBELT_FIELD_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf5SandboxR5SeatbeltFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf5SandboxR5SeatbeltStatus {
        contract,
        mac_field_smoke_script_ready: ready(|f| f.mac_field_smoke_script)
            && mac_field_smoke_script_ready(),
        mock_smoke_script_ready: ready(|f| f.mock_smoke_script) && mock_smoke_script_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        seatbelt_profile_gate_ready: ready(|f| f.seatbelt_profile_gate)
            && macos_seatbelt_renderer_product_ready(),
        optin_env_documented_ready: ready(|f| f.optin_env_documented) && optin_env_documented(),
        seatbelt_optin_env: CPF5_SEATBELT_OPTIN_ENV.to_string(),
    }
}

pub fn cpf5_sandbox_r5_seatbelt_field_ready() -> bool {
    let st = cpf5_sandbox_r5_seatbelt_status();
    cpf5_sandbox_r5_seatbelt_fixture()
        .is_some_and(|f| f.contract == CPF5_SANDBOX_R5_SEATBELT_FIELD_CONTRACT)
        && st.mac_field_smoke_script_ready
        && st.mock_smoke_script_ready
        && st.operator_record_ready
        && st.seatbelt_profile_gate_ready
        && st.optin_env_documented_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5_sandbox_r5_fixture_parses() {
        let f = cpf5_sandbox_r5_seatbelt_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5_SANDBOX_R5_SEATBELT_FIELD_CONTRACT);
    }

    #[test]
    fn cpf5_sandbox_r5_field_gate() {
        assert!(cpf5_sandbox_r5_seatbelt_field_ready());
    }
}
