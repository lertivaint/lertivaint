//! CPF-7 program R0 — MV3 uzantı saha baz çizgi (IPC + export JSON).

use serde::{Deserialize, Serialize};

pub const CPF7_EXTENSIONS_BASELINE_CONTRACT: &str = "cpf7-extensions-baseline-v1";
pub const CPF7_EXTENSIONS_R0_BASELINE_CONTRACT: &str = "cpf7-extensions-r0-baseline-v1";

#[allow(dead_code)]
#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsR0BaselineFixture {
    pub contract: String,
    pub shell_field_tier_ipc: bool,
    pub shell_export_json: bool,
    pub extensions_rubric: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsR0BaselineStatus {
    pub contract: String,
    pub shell_field_tier_ipc_ready: bool,
    pub shell_export_json_ready: bool,
    pub extensions_rubric_ready: bool,
    pub program_doc_ready: bool,
    pub verify_script_ready: bool,
}

fn shell_field_tier_ipc_ready() -> bool {
    const LIB: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/src-tauri/src/lib.rs"
    ));
    LIB.contains(CPF7_EXTENSIONS_BASELINE_CONTRACT)
        && LIB.contains("field_tier")
        && LIB.contains("field_completeness_percent")
        && LIB.contains("fn build_shell_extensions_parity_status")
}

fn shell_export_json_ready() -> bool {
    const LIB: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/src-tauri/src/lib.rs"
    ));
    LIB.contains("fn shell_export_extensions_parity_status_json")
        && LIB.contains("cpf7-extensions-status-last.json")
}

fn extensions_rubric_ready() -> bool {
    const EXT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-extensions/src/lib.rs"
    ));
    EXT.contains("extensions_field_tier") && EXT.contains("cpf7_field_completeness_percent")
}

fn program_doc_ready() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF7_EXTENSIONS_100.md"
    ));
    DOC.contains(CPF7_EXTENSIONS_BASELINE_CONTRACT)
        && DOC.contains("verify-cpf7-extensions-r0-baseline.mjs")
        && DOC.contains("cpf7-extensions-status-last.json")
}

fn verify_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf7-extensions-r0-baseline.mjs"
    ));
    SCRIPT.contains(CPF7_EXTENSIONS_BASELINE_CONTRACT)
}

#[allow(dead_code)]
pub fn cpf7_extensions_r0_baseline_fixture() -> Option<Cpf7ExtensionsR0BaselineFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7-extensions-r0-baseline-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7_extensions_r0_baseline_status() -> Cpf7ExtensionsR0BaselineStatus {
    Cpf7ExtensionsR0BaselineStatus {
        contract: CPF7_EXTENSIONS_R0_BASELINE_CONTRACT.to_string(),
        shell_field_tier_ipc_ready: shell_field_tier_ipc_ready(),
        shell_export_json_ready: shell_export_json_ready(),
        extensions_rubric_ready: extensions_rubric_ready(),
        program_doc_ready: program_doc_ready(),
        verify_script_ready: verify_script_ready(),
    }
}

pub fn cpf7_extensions_r0_baseline_gate_ready() -> bool {
    let st = cpf7_extensions_r0_baseline_status();
    st.shell_field_tier_ipc_ready
        && st.shell_export_json_ready
        && st.extensions_rubric_ready
        && st.program_doc_ready
        && st.verify_script_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7_extensions_r0_baseline_gate() {
        assert!(
            cpf7_extensions_r0_baseline_gate_ready(),
            "{:?}",
            cpf7_extensions_r0_baseline_status()
        );
    }

    #[test]
    fn cpf7_extensions_r0_fixture_contract() {
        let fx = cpf7_extensions_r0_baseline_fixture().expect("fixture");
        assert_eq!(fx.contract, CPF7_EXTENSIONS_R0_BASELINE_CONTRACT);
    }
}
