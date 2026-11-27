//! CPF-6 program R3 — WPT alt küme saha manifest + operatör kaydı (tam WPT koşusu değil).

use crate::cpf6r3_wpt_subset::{cpf6r3_wpt_subset_status, CPF6R3_WPT_SUBSET_MIN};
use serde::{Deserialize, Serialize};

pub const CPF6_WEB_COMPAT_R3_WPT_FIELD_CONTRACT: &str = "cpf6-web-compat-r3-wpt-field-v1";
pub const CPF6_WPT_FIELD_DEFAULT_LIMIT: usize = 5;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatR3WptFieldFixture {
    pub contract: String,
    pub mac_field_smoke_script: bool,
    pub field_probe_script: bool,
    pub operator_record_json: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatR3WptFieldStatus {
    pub contract: String,
    pub mac_field_smoke_script_ready: bool,
    pub field_probe_script_ready: bool,
    pub operator_record_ready: bool,
    pub competitor_wpt_subset_ready: bool,
    pub wpt_field_test_limit: usize,
    pub wpt_subset_count: usize,
}

fn mac_field_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf6-wpt-field-smoke.sh"
    ));
    SCRIPT.contains(CPF6_WEB_COMPAT_R3_WPT_FIELD_CONTRACT)
        && SCRIPT.contains("cpf6-wpt-field-last.json")
        && SCRIPT.contains("verify-cpf6-wpt-subset.mjs")
}

fn field_probe_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf6-wpt-field-probe.mjs"
    ));
    SCRIPT.contains(CPF6_WEB_COMPAT_R3_WPT_FIELD_CONTRACT) && SCRIPT.contains("test_limit")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF6_WEB_COMPAT_100.md"
    ));
    DOC.contains("mac-explorer-cpf6-wpt-field-smoke.sh")
        && DOC.contains("verify-cpf6-web-compat-r3-wpt-field.mjs")
        && DOC.contains("cpf6-wpt-field-last.json")
}

pub fn cpf6_web_compat_r3_wpt_field_fixture() -> Option<Cpf6WebCompatR3WptFieldFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6-web-compat-r3-wpt-field-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6_web_compat_r3_wpt_field_status() -> Cpf6WebCompatR3WptFieldStatus {
    let fixture = cpf6_web_compat_r3_wpt_field_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6_WEB_COMPAT_R3_WPT_FIELD_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf6WebCompatR3WptFieldFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let r3 = cpf6r3_wpt_subset_status();
    Cpf6WebCompatR3WptFieldStatus {
        contract,
        mac_field_smoke_script_ready: ready(|f| f.mac_field_smoke_script)
            && mac_field_smoke_script_ready(),
        field_probe_script_ready: ready(|f| f.field_probe_script) && field_probe_script_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        competitor_wpt_subset_ready: r3.wpt_subset_manifest_ready
            && r3.ci_workflow_hook_ready
            && r3.settings_wpt_surface_ready,
        wpt_field_test_limit: CPF6_WPT_FIELD_DEFAULT_LIMIT
            .min(r3.wpt_subset_count.max(CPF6R3_WPT_SUBSET_MIN)),
        wpt_subset_count: r3.wpt_subset_count,
    }
}

pub fn cpf6_web_compat_r3_wpt_field_ready() -> bool {
    let st = cpf6_web_compat_r3_wpt_field_status();
    cpf6_web_compat_r3_wpt_field_fixture()
        .is_some_and(|f| f.contract == CPF6_WEB_COMPAT_R3_WPT_FIELD_CONTRACT)
        && st.mac_field_smoke_script_ready
        && st.field_probe_script_ready
        && st.operator_record_ready
        && st.competitor_wpt_subset_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6_web_compat_r3_fixture_parses() {
        let f = cpf6_web_compat_r3_wpt_field_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6_WEB_COMPAT_R3_WPT_FIELD_CONTRACT);
    }

    #[test]
    fn cpf6_web_compat_r3_field_gate() {
        assert!(cpf6_web_compat_r3_wpt_field_ready());
    }
}
