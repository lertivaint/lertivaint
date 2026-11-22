//! CPF-5 SF-4 — Windows Job Object üretim yolu.

use serde::{Deserialize, Serialize};

pub const CPF5_SANDBOX_SF4_WINDOWS_JOB_CONTRACT: &str = "cpf5-sandbox-sf4-windows-job-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxSf4WindowsJobFixture {
    pub contract: String,
    pub windows_sandbox_module: bool,
    pub renderer_attach_hook: bool,
    pub platform_phase_windows_job: bool,
    pub adr_469: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxSf4WindowsJobStatus {
    pub contract: String,
    pub windows_sandbox_module_ready: bool,
    pub renderer_attach_hook_ready: bool,
    pub platform_phase_windows_job_ready: bool,
    pub adr_469_ready: bool,
}

fn windows_sandbox_module_ready() -> bool {
    const RS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-core/src/windows_sandbox.rs"
    ));
    RS.contains("try_apply_windows_renderer_job_object")
        && RS.contains(WINDOWS_JOB_OBJECT_ENV)
}

const WINDOWS_JOB_OBJECT_ENV: &str = "LERTIVAINT_WINDOWS_JOB_OBJECT";

fn renderer_attach_hook_ready() -> bool {
    const RS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-renderer/src/lib.rs"
    ));
    RS.contains("try_apply_windows_renderer_job_object")
}

fn platform_phase_windows_job_ready() -> bool {
    const RS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-core/src/sandbox.rs"
    ));
    RS.contains("WindowsJobObject") && RS.contains("windows_job_production")
}

fn adr_469_ready() -> bool {
    const ADR: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/adr/469-cpf5-sf4-windows-renderer-sandbox.md"
    ));
    ADR.contains("CreateJobObjectW") && ADR.contains("AppContainer")
}

pub fn cpf5_sandbox_sf4_windows_job_fixture() -> Option<Cpf5SandboxSf4WindowsJobFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5-sandbox-sf4-windows-job-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf5_sandbox_sf4_windows_job_status() -> Cpf5SandboxSf4WindowsJobStatus {
    let fixture = cpf5_sandbox_sf4_windows_job_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5_SANDBOX_SF4_WINDOWS_JOB_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf5SandboxSf4WindowsJobFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    Cpf5SandboxSf4WindowsJobStatus {
        contract,
        windows_sandbox_module_ready: ready(|f| f.windows_sandbox_module)
            && windows_sandbox_module_ready(),
        renderer_attach_hook_ready: ready(|f| f.renderer_attach_hook) && renderer_attach_hook_ready(),
        platform_phase_windows_job_ready: ready(|f| f.platform_phase_windows_job)
            && platform_phase_windows_job_ready(),
        adr_469_ready: ready(|f| f.adr_469) && adr_469_ready(),
    }
}

pub fn cpf5_sandbox_sf4_windows_job_ready() -> bool {
    let st = cpf5_sandbox_sf4_windows_job_status();
    cpf5_sandbox_sf4_windows_job_fixture()
        .is_some_and(|f| f.contract == CPF5_SANDBOX_SF4_WINDOWS_JOB_CONTRACT)
        && st.windows_sandbox_module_ready
        && st.renderer_attach_hook_ready
        && st.platform_phase_windows_job_ready
        && st.adr_469_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5_sandbox_sf4_fixture_parses() {
        let f = cpf5_sandbox_sf4_windows_job_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5_SANDBOX_SF4_WINDOWS_JOB_CONTRACT);
    }

    #[test]
    fn cpf5_sandbox_sf4_windows_job_gate() {
        assert!(cpf5_sandbox_sf4_windows_job_ready());
    }
}