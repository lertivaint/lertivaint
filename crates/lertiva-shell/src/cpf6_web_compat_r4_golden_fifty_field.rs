//! CPF-6 program R4 — golden canlı 50 katalog saha smoke (günlük alt küme, tam 50 için tam matris).

use crate::cpf6r4_golden_fifty::cpf6r4_golden_fifty_status;
use lertiva_core::web_compat::CPF6_GOLDEN_LIVE_TARGET;
use serde::{Deserialize, Serialize};

pub const CPF6_WEB_COMPAT_R4_GOLDEN_FIFTY_FIELD_CONTRACT: &str =
    "cpf6-web-compat-r4-golden-fifty-field-v1";
pub const CPF6_GOLDEN_FIFTY_FIELD_DEFAULT_LIMIT: usize = 10;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatR4GoldenFiftyFieldFixture {
    pub contract: String,
    pub mac_field_smoke_script: bool,
    pub field_probe_script: bool,
    pub operator_record_json: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6WebCompatR4GoldenFiftyFieldStatus {
    pub contract: String,
    pub mac_field_smoke_script_ready: bool,
    pub field_probe_script_ready: bool,
    pub operator_record_ready: bool,
    pub competitor_golden_fifty_ready: bool,
    pub golden_fifty_field_url_limit: usize,
    pub golden_live_target: usize,
    pub golden_live_url_count: usize,
}

fn mac_field_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf6-golden-fifty-field-smoke.sh"
    ));
    SCRIPT.contains(CPF6_WEB_COMPAT_R4_GOLDEN_FIFTY_FIELD_CONTRACT)
        && SCRIPT.contains("cpf6-golden-fifty-field-last.json")
        && SCRIPT.contains("mac-explorer-bundled-renderer-smoke.sh")
}

fn field_probe_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf6-golden-fifty-field-probe.mjs"
    ));
    SCRIPT.contains(CPF6_WEB_COMPAT_R4_GOLDEN_FIFTY_FIELD_CONTRACT)
        && SCRIPT.contains("url_limit")
        && SCRIPT.contains("golden_live_target")
}

fn operator_record_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF6_WEB_COMPAT_100.md"
    ));
    DOC.contains("mac-explorer-cpf6-golden-fifty-field-smoke.sh")
        && DOC.contains("verify-cpf6-web-compat-r4-golden-fifty-field.mjs")
        && DOC.contains("cpf6-golden-fifty-field-last.json")
}

pub fn cpf6_web_compat_r4_golden_fifty_field_fixture(
) -> Option<Cpf6WebCompatR4GoldenFiftyFieldFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6-web-compat-r4-golden-fifty-field-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6_web_compat_r4_golden_fifty_field_status() -> Cpf6WebCompatR4GoldenFiftyFieldStatus {
    let fixture = cpf6_web_compat_r4_golden_fifty_field_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6_WEB_COMPAT_R4_GOLDEN_FIFTY_FIELD_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf6WebCompatR4GoldenFiftyFieldFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    let r4 = cpf6r4_golden_fifty_status();
    Cpf6WebCompatR4GoldenFiftyFieldStatus {
        contract,
        mac_field_smoke_script_ready: ready(|f| f.mac_field_smoke_script)
            && mac_field_smoke_script_ready(),
        field_probe_script_ready: ready(|f| f.field_probe_script) && field_probe_script_ready(),
        operator_record_ready: ready(|f| f.operator_record_json) && operator_record_documented(),
        competitor_golden_fifty_ready: r4.golden_fifty_catalog_ready
            && r4.sync_script_surface_ready
            && r4.settings_golden_fifty_surface_ready,
        golden_fifty_field_url_limit: CPF6_GOLDEN_FIFTY_FIELD_DEFAULT_LIMIT
            .min(r4.golden_live_url_count.max(1)),
        golden_live_target: CPF6_GOLDEN_LIVE_TARGET,
        golden_live_url_count: r4.golden_live_url_count,
    }
}

pub fn cpf6_web_compat_r4_golden_fifty_field_ready() -> bool {
    let st = cpf6_web_compat_r4_golden_fifty_field_status();
    cpf6_web_compat_r4_golden_fifty_field_fixture()
        .is_some_and(|f| f.contract == CPF6_WEB_COMPAT_R4_GOLDEN_FIFTY_FIELD_CONTRACT)
        && st.mac_field_smoke_script_ready
        && st.field_probe_script_ready
        && st.operator_record_ready
        && st.competitor_golden_fifty_ready
        && st.golden_live_url_count == CPF6_GOLDEN_LIVE_TARGET
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6_web_compat_r4_fixture_parses() {
        let f = cpf6_web_compat_r4_golden_fifty_field_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6_WEB_COMPAT_R4_GOLDEN_FIFTY_FIELD_CONTRACT);
    }

    #[test]
    fn cpf6_web_compat_r4_field_gate() {
        assert!(cpf6_web_compat_r4_golden_fifty_field_ready());
        assert_eq!(
            crate::cpf6r4_golden_fifty::CPF6R4_GOLDEN_FIFTY_CONTRACT,
            "cpf6r4-golden-fifty-v1"
        );
    }
}
