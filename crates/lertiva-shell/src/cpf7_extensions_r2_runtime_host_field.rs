//! CPF-7 program R2 — macOS MVP runtime host product smoke saha kaydı.

use crate::cpf7r1_runtime_host::cpf7r1_runtime_host_status;
use serde::{Deserialize, Serialize};

pub const CPF7_EXTENSIONS_R2_RUNTIME_HOST_FIELD_CONTRACT: &str =
    "cpf7-extensions-r2-runtime-host-field-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsR2RuntimeHostFieldFixture {
    pub contract: String,
    pub mac_field_smoke_script: bool,
    pub field_probe_script: bool,
    pub operator_record_json: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsR2RuntimeHostFieldStatus {
    pub contract: String,
    pub mac_field_smoke_script_ready: bool,
    pub field_probe_script_ready: bool,
    pub operator_record_ready: bool,
    pub competitor_runtime_host_ready: bool,
    pub field_smoke_script: &'static str,
}

fn mac_field_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf7-runtime-host-field-smoke.sh"
    ));
    SCRIPT.contains(CPF7_EXTENSIONS_R2_RUNTIME_HOST_FIELD_CONTRACT)
        && SCRIPT.contains("cpf7-runtime-host-field-last.json")
        && SCRIPT.contains("run-extensions-product-smoke.sh")
}

fn field_probe_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf7-runtime-host-field-probe.mjs"
    ));
    SCRIPT.contains(CPF7_EXTENSIONS_R2_RUNTIME_HOST_FIELD_CONTRACT)
        && SCRIPT.contains("mvp_extension_id")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF7_EXTENSIONS_100.md"
    ));
    DOC.contains("mac-explorer-cpf7-runtime-host-field-smoke.sh")
        && DOC.contains("verify-cpf7-extensions-r2-runtime-host-field.mjs")
        && DOC.contains("cpf7-runtime-host-field-last.json")
}

pub fn cpf7_extensions_r2_runtime_host_field_fixture(
) -> Option<Cpf7ExtensionsR2RuntimeHostFieldFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7-extensions-r2-runtime-host-field-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7_extensions_r2_runtime_host_field_status() -> Cpf7ExtensionsR2RuntimeHostFieldStatus {
    let fixture = cpf7_extensions_r2_runtime_host_field_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7_EXTENSIONS_R2_RUNTIME_HOST_FIELD_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf7ExtensionsR2RuntimeHostFieldFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    let r1 = cpf7r1_runtime_host_status();
    let competitor_runtime_host_ready =
        r1.mvp_smoke_script_ready && r1.runtime_host_ipc_ready && r1.sideload_ack_flow_ready;
    Cpf7ExtensionsR2RuntimeHostFieldStatus {
        contract,
        mac_field_smoke_script_ready: ready(|f| f.mac_field_smoke_script)
            && mac_field_smoke_script_ready(),
        field_probe_script_ready: ready(|f| f.field_probe_script) && field_probe_script_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        competitor_runtime_host_ready,
        field_smoke_script: "run-extensions-product-smoke.sh",
    }
}

pub fn cpf7_extensions_r2_runtime_host_field_ready() -> bool {
    let st = cpf7_extensions_r2_runtime_host_field_status();
    cpf7_extensions_r2_runtime_host_field_fixture()
        .is_some_and(|f| f.contract == CPF7_EXTENSIONS_R2_RUNTIME_HOST_FIELD_CONTRACT)
        && st.mac_field_smoke_script_ready
        && st.field_probe_script_ready
        && st.operator_record_ready
        && st.competitor_runtime_host_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7_extensions_r2_fixture_parses() {
        let f = cpf7_extensions_r2_runtime_host_field_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7_EXTENSIONS_R2_RUNTIME_HOST_FIELD_CONTRACT);
    }

    #[test]
    fn cpf7_extensions_r2_runtime_host_field_gate() {
        assert!(cpf7_extensions_r2_runtime_host_field_ready());
    }
}
