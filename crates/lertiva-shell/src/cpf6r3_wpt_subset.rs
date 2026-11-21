//! CPF-6R-3 — WPT alt küme manifesti + `web-compat` CI kancası (tam koşu değil).

use serde::{Deserialize, Serialize};

pub const CPF6R3_WPT_SUBSET_CONTRACT: &str = "cpf6r3-wpt-subset-v1";
pub const CPF6R3_WPT_SUBSET_MIN: usize = 5;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
struct WptSubsetEntry {
    id: String,
    path: String,
    tier: String,
}

#[derive(Clone, Debug, Deserialize)]
struct WptSubsetManifest {
    tests: Vec<WptSubsetEntry>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6R3WptSubsetFixture {
    pub contract: String,
    pub wpt_subset_manifest: bool,
    pub ci_workflow_hook: bool,
    pub settings_wpt_surface: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6R3WptSubsetStatus {
    pub contract: String,
    pub wpt_subset_manifest_ready: bool,
    pub ci_workflow_hook_ready: bool,
    pub settings_wpt_surface_ready: bool,
    pub wpt_subset_count: usize,
    pub wpt_subset_min: usize,
}

fn load_wpt_subset() -> Option<WptSubsetManifest> {
    const RAW: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/web-compat/cpf6-wpt-subset.json"
    ));
    serde_json::from_str(RAW).ok()
}

fn wpt_subset_manifest_ready() -> bool {
    load_wpt_subset().is_some_and(|m| {
        m.tests.len() >= CPF6R3_WPT_SUBSET_MIN
            && m.tests.iter().all(|t| {
                !t.id.is_empty() && !t.path.is_empty() && (t.tier == "smoke" || t.tier == "weekly")
            })
    })
}

fn ci_workflow_hook_ready() -> bool {
    const WF: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.github/workflows/web-compat.yml"
    ));
    WF.contains("verify-cpf6-wpt-subset.mjs") && WF.contains("wpt-subset-gate")
}

pub fn cpf6r3_wpt_subset_fixture() -> Option<Cpf6R3WptSubsetFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6r3-wpt-subset-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6r3_wpt_subset_status() -> Cpf6R3WptSubsetStatus {
    let fixture = cpf6r3_wpt_subset_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6R3_WPT_SUBSET_CONTRACT.to_string());
    let wpt_count = load_wpt_subset().map(|m| m.tests.len()).unwrap_or(0);
    let ready = |flag: fn(&Cpf6R3WptSubsetFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf6R3WptSubsetStatus {
        contract,
        wpt_subset_manifest_ready: ready(|f| f.wpt_subset_manifest) && wpt_subset_manifest_ready(),
        ci_workflow_hook_ready: ready(|f| f.ci_workflow_hook) && ci_workflow_hook_ready(),
        settings_wpt_surface_ready: ready(|f| f.settings_wpt_surface),
        wpt_subset_count: wpt_count,
        wpt_subset_min: CPF6R3_WPT_SUBSET_MIN,
    }
}

pub fn cpf6r3_competitor_contract_ready() -> bool {
    let st = cpf6r3_wpt_subset_status();
    cpf6r3_wpt_subset_fixture().is_some_and(|f| f.contract == CPF6R3_WPT_SUBSET_CONTRACT)
        && st.wpt_subset_manifest_ready
        && st.ci_workflow_hook_ready
        && st.settings_wpt_surface_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6r3_fixture_parses() {
        let f = cpf6r3_wpt_subset_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6R3_WPT_SUBSET_CONTRACT);
    }

    #[test]
    fn cpf6r3_competitor_contract_gate() {
        assert!(cpf6r3_competitor_contract_ready());
    }
}
