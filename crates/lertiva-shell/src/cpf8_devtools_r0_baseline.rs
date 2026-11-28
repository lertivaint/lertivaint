//! CPF-8 program R0 — DevTools saha baz çizgi (IPC + export JSON).

use serde::{Deserialize, Serialize};

pub const CPF8_DEVTOOLS_BASELINE_CONTRACT: &str = "cpf8-devtools-baseline-v1";
pub const CPF8_DEVTOOLS_R0_BASELINE_CONTRACT: &str = "cpf8-devtools-r0-baseline-v1";

#[allow(dead_code)]
#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsR0BaselineFixture {
    pub contract: String,
    pub shell_field_tier_ipc: bool,
    pub shell_export_json: bool,
    pub devtools_rubric: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsR0BaselineStatus {
    pub contract: String,
    pub shell_field_tier_ipc_ready: bool,
    pub shell_export_json_ready: bool,
    pub devtools_rubric_ready: bool,
    pub program_doc_ready: bool,
    pub verify_script_ready: bool,
}

fn tauri_csp_ipc_connect_ready() -> bool {
    const CONF: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/src-tauri/tauri.conf.json"
    ));
    CONF.contains("connect-src")
        && CONF.contains("ipc:")
        && CONF.contains("http://ipc.localhost")
        && CONF.contains("connect-src 'self'")
}

fn shell_field_tier_ipc_ready() -> bool {
    const LIB: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/src-tauri/src/lib.rs"
    ));
    tauri_csp_ipc_connect_ready()
        && LIB.contains(CPF8_DEVTOOLS_BASELINE_CONTRACT)
        && LIB.contains("field_tier")
        && LIB.contains("field_completeness_percent")
        && LIB.contains("fn build_shell_devtools_parity_status")
}

fn shell_export_json_ready() -> bool {
    const LIB: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/src-tauri/src/lib.rs"
    ));
    LIB.contains("fn shell_export_devtools_parity_status_json")
        && LIB.contains("cpf8-devtools-status-last.json")
}

fn devtools_rubric_ready() -> bool {
    const CORE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-core/src/devtools.rs"
    ));
    CORE.contains("devtools_field_tier") && CORE.contains("cpf8_field_completeness_percent")
}

fn program_doc_ready() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF8_DEVTOOLS_100.md"
    ));
    DOC.contains(CPF8_DEVTOOLS_BASELINE_CONTRACT)
        && DOC.contains("verify-cpf8-devtools-r0-baseline.mjs")
        && DOC.contains("cpf8-devtools-status-last.json")
}

fn verify_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf8-devtools-r0-baseline.mjs"
    ));
    SCRIPT.contains(CPF8_DEVTOOLS_BASELINE_CONTRACT)
}

#[allow(dead_code)]
pub fn cpf8_devtools_r0_baseline_fixture() -> Option<Cpf8DevToolsR0BaselineFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf8-devtools-r0-baseline-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf8_devtools_r0_baseline_status() -> Cpf8DevToolsR0BaselineStatus {
    Cpf8DevToolsR0BaselineStatus {
        contract: CPF8_DEVTOOLS_R0_BASELINE_CONTRACT.to_string(),
        shell_field_tier_ipc_ready: shell_field_tier_ipc_ready(),
        shell_export_json_ready: shell_export_json_ready(),
        devtools_rubric_ready: devtools_rubric_ready(),
        program_doc_ready: program_doc_ready(),
        verify_script_ready: verify_script_ready(),
    }
}

pub fn cpf8_devtools_r0_baseline_gate_ready() -> bool {
    let st = cpf8_devtools_r0_baseline_status();
    st.shell_field_tier_ipc_ready
        && st.shell_export_json_ready
        && st.devtools_rubric_ready
        && st.program_doc_ready
        && st.verify_script_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf8_devtools_r0_baseline_gate() {
        assert!(
            cpf8_devtools_r0_baseline_gate_ready(),
            "{:?}",
            cpf8_devtools_r0_baseline_status()
        );
    }

    #[test]
    fn cpf8_devtools_r0_fixture_contract() {
        let fx = cpf8_devtools_r0_baseline_fixture().expect("fixture");
        assert_eq!(fx.contract, CPF8_DEVTOOLS_R0_BASELINE_CONTRACT);
    }
}
