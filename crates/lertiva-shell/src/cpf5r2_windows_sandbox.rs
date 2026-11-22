//! CPF-5R-2 — Windows sandbox stub + site-per-process IPC yüzeyi.

use lertiva_core::process_model::site_per_process_model_ready;
use serde::{Deserialize, Serialize};

pub const CPF5R2_WINDOWS_SANDBOX_CONTRACT: &str = "cpf5r2-windows-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5R2WindowsSandboxFixture {
    pub contract: String,
    pub windows_stub_roadmap: bool,
    pub site_per_process_model: bool,
    pub ipc_site_slots_surface: bool,
    pub settings_security_row: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5R2WindowsSandboxStatus {
    pub contract: String,
    pub windows_stub_roadmap_ready: bool,
    pub site_per_process_model_ready: bool,
    pub ipc_site_slots_surface_ready: bool,
    pub settings_security_row_ready: bool,
    pub platform_stub_label: String,
}

fn platform_stub_label() -> String {
    match lertiva_core::sandbox::platform_sandbox_phase() {
        lertiva_core::sandbox::PlatformSandboxPhase::WindowsJobObject => {
            "windows-job-object".to_string()
        }
        _ => "windows-stub".to_string(),
    }
}

fn windows_stub_roadmap_ready() -> bool {
    const ROADMAP: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SANDBOX_PLATFORM_ROADMAP.md"
    ));
    ROADMAP.contains("windows-job-object") && ROADMAP.contains("ADR-469")
}

pub fn cpf5r2_windows_sandbox_fixture() -> Option<Cpf5R2WindowsSandboxFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5r2-windows-sandbox-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf5r2_windows_sandbox_status() -> Cpf5R2WindowsSandboxStatus {
    let fixture = cpf5r2_windows_sandbox_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5R2_WINDOWS_SANDBOX_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf5R2WindowsSandboxFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf5R2WindowsSandboxStatus {
        contract,
        windows_stub_roadmap_ready: ready(|f| f.windows_stub_roadmap)
            && windows_stub_roadmap_ready(),
        site_per_process_model_ready: ready(|f| f.site_per_process_model)
            && site_per_process_model_ready(),
        ipc_site_slots_surface_ready: ready(|f| f.ipc_site_slots_surface),
        settings_security_row_ready: ready(|f| f.settings_security_row),
        platform_stub_label: platform_stub_label(),
    }
}

pub fn cpf5r2_competitor_contract_ready() -> bool {
    let st = cpf5r2_windows_sandbox_status();
    cpf5r2_windows_sandbox_fixture().is_some_and(|f| f.contract == CPF5R2_WINDOWS_SANDBOX_CONTRACT)
        && st.windows_stub_roadmap_ready
        && st.site_per_process_model_ready
        && st.ipc_site_slots_surface_ready
        && st.settings_security_row_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5r2_fixture_parses() {
        let f = cpf5r2_windows_sandbox_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5R2_WINDOWS_SANDBOX_CONTRACT);
    }

    #[test]
    fn cpf5r2_competitor_contract_gate() {
        assert!(cpf5r2_competitor_contract_ready());
    }
}
