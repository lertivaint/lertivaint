//! CPF-7 program R4 — referans golden manifest saha smoke (5 hedef).

use crate::cpf7r3_golden_green::cpf7r3_golden_green_status;
use lertiva_extensions::CPF7_REFERENCE_GOLDEN_COUNT;
use serde::{Deserialize, Serialize};

pub const CPF7_EXTENSIONS_R4_GOLDEN_GREEN_FIELD_CONTRACT: &str =
    "cpf7-extensions-r4-golden-green-field-v1";
pub const CPF7_GOLDEN_GREEN_FIELD_DEFAULT_LIMIT: usize = CPF7_REFERENCE_GOLDEN_COUNT;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsR4GoldenGreenFieldFixture {
    pub contract: String,
    pub mac_field_smoke_script: bool,
    pub field_probe_script: bool,
    pub operator_record_json: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7ExtensionsR4GoldenGreenFieldStatus {
    pub contract: String,
    pub mac_field_smoke_script_ready: bool,
    pub field_probe_script_ready: bool,
    pub operator_record_ready: bool,
    pub competitor_golden_green_ready: bool,
    pub golden_green_field_id_limit: usize,
    pub reference_golden_target: usize,
    pub reference_golden_manifest_count: usize,
}

fn mac_field_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf7-golden-green-field-smoke.sh"
    ));
    SCRIPT.contains(CPF7_EXTENSIONS_R4_GOLDEN_GREEN_FIELD_CONTRACT)
        && SCRIPT.contains("cpf7-golden-green-field-last.json")
        && SCRIPT.contains("run-extensions-reference-golden-smoke.sh")
}

fn field_probe_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf7-golden-green-field-probe.mjs"
    ));
    SCRIPT.contains(CPF7_EXTENSIONS_R4_GOLDEN_GREEN_FIELD_CONTRACT)
        && SCRIPT.contains("id_limit")
        && SCRIPT.contains("reference_golden_target")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF7_EXTENSIONS_100.md"
    ));
    DOC.contains("mac-explorer-cpf7-golden-green-field-smoke.sh")
        && DOC.contains("verify-cpf7-extensions-r4-golden-green-field.mjs")
        && DOC.contains("cpf7-golden-green-field-last.json")
}

pub fn cpf7_extensions_r4_golden_green_field_fixture(
) -> Option<Cpf7ExtensionsR4GoldenGreenFieldFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7-extensions-r4-golden-green-field-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7_extensions_r4_golden_green_field_status() -> Cpf7ExtensionsR4GoldenGreenFieldStatus {
    let fixture = cpf7_extensions_r4_golden_green_field_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7_EXTENSIONS_R4_GOLDEN_GREEN_FIELD_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf7ExtensionsR4GoldenGreenFieldFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    let r3 = cpf7r3_golden_green_status();
    Cpf7ExtensionsR4GoldenGreenFieldStatus {
        contract,
        mac_field_smoke_script_ready: ready(|f| f.mac_field_smoke_script)
            && mac_field_smoke_script_ready(),
        field_probe_script_ready: ready(|f| f.field_probe_script) && field_probe_script_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        competitor_golden_green_ready: r3.golden_five_manifests_ready
            && r3.reference_golden_smoke_script_ready
            && r3.settings_golden_green_surface_ready,
        golden_green_field_id_limit: CPF7_GOLDEN_GREEN_FIELD_DEFAULT_LIMIT,
        reference_golden_target: r3.reference_golden_target,
        reference_golden_manifest_count: r3.reference_golden_manifest_count,
    }
}

pub fn cpf7_extensions_r4_golden_green_field_ready() -> bool {
    let st = cpf7_extensions_r4_golden_green_field_status();
    cpf7_extensions_r4_golden_green_field_fixture()
        .is_some_and(|f| f.contract == CPF7_EXTENSIONS_R4_GOLDEN_GREEN_FIELD_CONTRACT)
        && st.mac_field_smoke_script_ready
        && st.field_probe_script_ready
        && st.operator_record_ready
        && st.competitor_golden_green_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7_extensions_r4_fixture_parses() {
        let f = cpf7_extensions_r4_golden_green_field_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7_EXTENSIONS_R4_GOLDEN_GREEN_FIELD_CONTRACT);
    }

    #[test]
    fn cpf7_extensions_r4_golden_green_field_gate() {
        assert!(cpf7_extensions_r4_golden_green_field_ready());
    }

    #[test]
    fn golden_green_field_matches_r3_contract() {
        assert_eq!(
            crate::cpf7r3_golden_green::CPF7R3_GOLDEN_GREEN_CONTRACT,
            "cpf7r3-golden-green-v1"
        );
    }
}
