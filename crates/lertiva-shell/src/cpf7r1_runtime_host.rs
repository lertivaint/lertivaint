//! CPF-7R-1 — MV3 MVP runtime host smoke + sideload ack IPC + ayarlar yüzeyi.

use serde::{Deserialize, Serialize};

pub const CPF7R1_RUNTIME_HOST_CONTRACT: &str = "cpf7r1-runtime-host-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7R1RuntimeHostFixture {
    pub contract: String,
    pub mvp_smoke_script: bool,
    pub runtime_host_ipc: bool,
    pub settings_host_surface: bool,
    pub sideload_ack_flow: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7R1RuntimeHostStatus {
    pub contract: String,
    pub mvp_smoke_script_ready: bool,
    pub runtime_host_ipc_ready: bool,
    pub settings_host_surface_ready: bool,
    pub sideload_ack_flow_ready: bool,
}

fn mvp_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/run-extensions-product-smoke.sh"
    ));
    SCRIPT.contains("lertiva-extensions")
        && SCRIPT.contains("b10_")
        && SCRIPT.contains("extensions-product")
}

fn runtime_host_ipc_ready() -> bool {
    const LIB: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/src-tauri/src/lib.rs"
    ));
    LIB.contains("fn extension_runtime_host_status") && LIB.contains("set_extensions_sideload_ack")
}

fn sideload_ack_flow_ready() -> bool {
    const MAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/main.js"
    ));
    MAIN.contains("extension_runtime_host_status")
        && MAIN.contains("set_extensions_sideload_ack")
        && MAIN.contains("extensions-status-ready")
}

pub fn cpf7r1_runtime_host_fixture() -> Option<Cpf7R1RuntimeHostFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7r1-runtime-host-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7r1_runtime_host_status() -> Cpf7R1RuntimeHostStatus {
    let fixture = cpf7r1_runtime_host_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7R1_RUNTIME_HOST_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf7R1RuntimeHostFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf7R1RuntimeHostStatus {
        contract,
        mvp_smoke_script_ready: ready(|f| f.mvp_smoke_script) && mvp_smoke_script_ready(),
        runtime_host_ipc_ready: ready(|f| f.runtime_host_ipc) && runtime_host_ipc_ready(),
        settings_host_surface_ready: ready(|f| f.settings_host_surface),
        sideload_ack_flow_ready: ready(|f| f.sideload_ack_flow) && sideload_ack_flow_ready(),
    }
}

pub fn cpf7r1_competitor_contract_ready() -> bool {
    let st = cpf7r1_runtime_host_status();
    cpf7r1_runtime_host_fixture().is_some_and(|f| f.contract == CPF7R1_RUNTIME_HOST_CONTRACT)
        && st.mvp_smoke_script_ready
        && st.runtime_host_ipc_ready
        && st.settings_host_surface_ready
        && st.sideload_ack_flow_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7r1_fixture_parses() {
        let f = cpf7r1_runtime_host_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7R1_RUNTIME_HOST_CONTRACT);
    }

    #[test]
    fn cpf7r1_competitor_contract_gate() {
        assert!(cpf7r1_competitor_contract_ready());
    }
}
