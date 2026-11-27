//! Intel saha suite — repo zincirleri + mac-explorer-intel-field-saha-suite.sh.

use serde::{Deserialize, Serialize};

pub const INTEL_FIELD_SAHA_SUITE_CONTRACT: &str = "intel-field-saha-suite-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct IntelFieldSahaSuiteFixture {
    pub contract: String,
    pub depends_on: String,
    pub modes: Vec<String>,
    pub program_parity_gate: bool,
    pub suite_script: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct IntelFieldSahaSuiteStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub intel_field_saha_suite_ready: bool,
    pub shell_intel_field_program_ready: bool,
    pub fast_chain_ready: bool,
    pub suite_script_ready: bool,
    pub depends_on: String,
    pub suite_modes: Vec<String>,
}

pub fn intel_field_saha_suite_fixture() -> Option<IntelFieldSahaSuiteFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/intel-field-saha-suite-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

const FAST_CHAIN_SCRIPTS: &[&str] = &[
    "verify-cpf-intel-field-program-chain.mjs",
    "verify-shell-intel-field-program-chain.mjs",
];

fn fast_chain_documented() -> bool {
    const SUITE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-intel-field-saha-suite.sh"
    ));
    const VERIFY: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-intel-field-saha-suite.mjs"
    ));
    FAST_CHAIN_SCRIPTS
        .iter()
        .all(|s| SUITE.contains(s) && VERIFY.contains(s))
        && SUITE.contains(INTEL_FIELD_SAHA_SUITE_CONTRACT)
        && SUITE.contains("intel-field-saha-suite-last.json")
}

fn suite_script_documented() -> bool {
    const OPS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/MAC_EXPLORER_OPERATIONS.md"
    ));
    const GH: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.github/workflows/intel-field-saha-suite.yml"
    ));
    OPS.contains("mac-explorer-intel-field-saha-suite.sh")
        && OPS.contains(INTEL_FIELD_SAHA_SUITE_CONTRACT)
        && GH.contains("intel-field-saha-suite")
}

pub fn intel_field_saha_suite_status() -> IntelFieldSahaSuiteStatus {
    let fixture = intel_field_saha_suite_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| INTEL_FIELD_SAHA_SUITE_CONTRACT.to_string());
    let depends_on = fixture
        .as_ref()
        .map(|f| f.depends_on.clone())
        .unwrap_or_else(|| crate::SHELL_INTEL_FIELD_PROGRAM_CHAIN_CONTRACT.to_string());
    let suite_modes = fixture
        .as_ref()
        .map(|f| f.modes.clone())
        .unwrap_or_else(|| vec!["fast".into(), "full".into(), "mac".into()]);
    let ready = |flag: fn(&IntelFieldSahaSuiteFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let shell_dep = depends_on == crate::SHELL_INTEL_FIELD_PROGRAM_CHAIN_CONTRACT;
    let shell_intel_field_program_ready =
        shell_dep && crate::shell_intel_field_program_signoff_ready();
    let fast_chain_ready = ready(|f| f.program_parity_gate) && fast_chain_documented();
    let suite_script_ready = ready(|f| f.suite_script) && suite_script_documented();
    let program_parity_gate_ready = fast_chain_ready && suite_script_ready;
    let intel_field_saha_suite_ready =
        program_parity_gate_ready && shell_intel_field_program_ready && suite_modes.len() >= 3;
    IntelFieldSahaSuiteStatus {
        contract,
        program_parity_gate_ready,
        intel_field_saha_suite_ready,
        shell_intel_field_program_ready,
        fast_chain_ready,
        suite_script_ready,
        depends_on,
        suite_modes,
    }
}

pub fn intel_field_saha_suite_ready() -> bool {
    let st = intel_field_saha_suite_status();
    intel_field_saha_suite_fixture().is_some_and(|f| f.contract == INTEL_FIELD_SAHA_SUITE_CONTRACT)
        && st.intel_field_saha_suite_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intel_field_saha_suite_fixture_parses() {
        let f = intel_field_saha_suite_fixture().expect("fixture");
        assert_eq!(f.contract, INTEL_FIELD_SAHA_SUITE_CONTRACT);
        assert_eq!(
            f.depends_on,
            crate::SHELL_INTEL_FIELD_PROGRAM_CHAIN_CONTRACT
        );
    }

    #[test]
    fn intel_field_saha_suite_gate() {
        assert!(intel_field_saha_suite_ready());
    }
}
