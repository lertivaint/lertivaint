//! CPF-5R-0 — sandbox platform matrisi + stub kapısı (Linux seccomp etiketi).

use lertiva_core::sandbox::{
    bpf_renderer_minimal_spec_ready, linux_seccomp_profile_label, platform_stub_gate_v2_ready,
    LINUX_CAPABILITY_MATRIX,
};
use serde::{Deserialize, Serialize};

pub const CPF5R0_SANDBOX_CONTRACT: &str = "cpf5r0-platform-v1";
pub const CPF5R0_LINUX_MATRIX_ROW_COUNT: usize = 6;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5R0SandboxFixture {
    pub contract: String,
    pub linux_capability_matrix: bool,
    pub platform_stub_gate_v2: bool,
    pub seccomp_profile_label: bool,
    pub settings_panel_surface: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5R0SandboxStatus {
    pub contract: String,
    pub linux_capability_matrix_ready: bool,
    pub platform_stub_gate_ready: bool,
    pub seccomp_profile_ready: bool,
    pub settings_panel_surface_ready: bool,
    pub capability_row_count: usize,
    pub linux_seccomp_profile: String,
}

pub fn cpf5r0_sandbox_fixture() -> Option<Cpf5R0SandboxFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5r0-sandbox-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf5r0_sandbox_status() -> Cpf5R0SandboxStatus {
    let fixture = cpf5r0_sandbox_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5R0_SANDBOX_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf5R0SandboxFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let matrix_ok = LINUX_CAPABILITY_MATRIX.len() == CPF5R0_LINUX_MATRIX_ROW_COUNT;
    Cpf5R0SandboxStatus {
        contract,
        linux_capability_matrix_ready: ready(|f| f.linux_capability_matrix) && matrix_ok,
        platform_stub_gate_ready: ready(|f| f.platform_stub_gate_v2)
            && platform_stub_gate_v2_ready(),
        seccomp_profile_ready: ready(|f| f.seccomp_profile_label)
            && bpf_renderer_minimal_spec_ready()
            && !linux_seccomp_profile_label().is_empty(),
        settings_panel_surface_ready: ready(|f| f.settings_panel_surface),
        capability_row_count: LINUX_CAPABILITY_MATRIX.len(),
        linux_seccomp_profile: linux_seccomp_profile_label().to_string(),
    }
}

pub fn cpf5r0_competitor_contract_ready() -> bool {
    let st = cpf5r0_sandbox_status();
    cpf5r0_sandbox_fixture().is_some_and(|f| f.contract == CPF5R0_SANDBOX_CONTRACT)
        && st.linux_capability_matrix_ready
        && st.platform_stub_gate_ready
        && st.seccomp_profile_ready
        && st.settings_panel_surface_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5r0_fixture_parses() {
        let f = cpf5r0_sandbox_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5R0_SANDBOX_CONTRACT);
        assert!(f.linux_capability_matrix);
    }

    #[test]
    fn cpf5r0_competitor_contract_gate() {
        assert!(cpf5r0_competitor_contract_ready());
    }
}
