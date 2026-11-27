//! CPF-6 program R2 — macOS golden URL bundled renderer saha smoke.

use crate::cpf6r1_golden_smoke::{cpf6r1_golden_smoke_status, CPF6R1_GOLDEN_ANCHOR_HOSTS};
use serde::{Deserialize, Serialize};

pub const CPF6_WEB_COMPAT_R2_GOLDEN_FIELD_CONTRACT: &str = "cpf6-web-compat-r2-golden-field-v1";
pub const CPF6_GOLDEN_FIELD_DEFAULT_LIMIT: usize = 3;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatR2GoldenFieldFixture {
    pub contract: String,
    pub mac_field_smoke_script: bool,
    pub field_probe_script: bool,
    pub operator_record_json: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatR2GoldenFieldStatus {
    pub contract: String,
    pub mac_field_smoke_script_ready: bool,
    pub field_probe_script_ready: bool,
    pub operator_record_ready: bool,
    pub competitor_golden_smoke_ready: bool,
    pub golden_field_url_limit: usize,
}

fn mac_field_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf6-golden-field-smoke.sh"
    ));
    SCRIPT.contains(CPF6_WEB_COMPAT_R2_GOLDEN_FIELD_CONTRACT)
        && SCRIPT.contains("cpf6-golden-smoke-last.json")
        && SCRIPT.contains("mac-explorer-bundled-renderer-smoke.sh")
}

fn field_probe_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf6-golden-field-probe.mjs"
    ));
    SCRIPT.contains(CPF6_WEB_COMPAT_R2_GOLDEN_FIELD_CONTRACT) && SCRIPT.contains("url_limit")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF6_WEB_COMPAT_100.md"
    ));
    DOC.contains("mac-explorer-cpf6-golden-field-smoke.sh")
        && DOC.contains("verify-cpf6-web-compat-r2-golden-field.mjs")
        && DOC.contains("cpf6-golden-smoke-last.json")
}

pub fn cpf6_web_compat_r2_golden_field_fixture() -> Option<Cpf6WebCompatR2GoldenFieldFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6-web-compat-r2-golden-field-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6_web_compat_r2_golden_field_status() -> Cpf6WebCompatR2GoldenFieldStatus {
    let fixture = cpf6_web_compat_r2_golden_field_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6_WEB_COMPAT_R2_GOLDEN_FIELD_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf6WebCompatR2GoldenFieldFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let r1 = cpf6r1_golden_smoke_status();
    Cpf6WebCompatR2GoldenFieldStatus {
        contract,
        mac_field_smoke_script_ready: ready(|f| f.mac_field_smoke_script)
            && mac_field_smoke_script_ready(),
        field_probe_script_ready: ready(|f| f.field_probe_script) && field_probe_script_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        competitor_golden_smoke_ready: r1.golden_smoke_script_ready && r1.golden_smoke_anchor_ready,
        golden_field_url_limit: CPF6_GOLDEN_FIELD_DEFAULT_LIMIT,
    }
}

pub fn cpf6_web_compat_r2_golden_field_ready() -> bool {
    let st = cpf6_web_compat_r2_golden_field_status();
    cpf6_web_compat_r2_golden_field_fixture()
        .is_some_and(|f| f.contract == CPF6_WEB_COMPAT_R2_GOLDEN_FIELD_CONTRACT)
        && st.mac_field_smoke_script_ready
        && st.field_probe_script_ready
        && st.operator_record_ready
        && st.competitor_golden_smoke_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6_web_compat_r2_fixture_parses() {
        let f = cpf6_web_compat_r2_golden_field_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6_WEB_COMPAT_R2_GOLDEN_FIELD_CONTRACT);
    }

    #[test]
    fn cpf6_web_compat_r2_field_gate() {
        assert!(cpf6_web_compat_r2_golden_field_ready());
    }

    #[test]
    fn golden_field_anchors_documented() {
        assert!(!CPF6R1_GOLDEN_ANCHOR_HOSTS.is_empty());
    }
}
