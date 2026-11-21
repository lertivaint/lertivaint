//! CPF-7R-3 — 5 referans uzantı manifesti yeşil (disk + smoke script).

use lertiva_extensions::{cpf7_reference_golden_ids, CPF7_REFERENCE_GOLDEN_COUNT};
use serde::{Deserialize, Serialize};

pub const CPF7R3_GOLDEN_GREEN_CONTRACT: &str = "cpf7r3-golden-green-v1";

#[derive(Clone, Debug, Deserialize)]
struct GoldenManifestEntry {
    id: String,
    manifest_path: String,
}

#[derive(Clone, Debug, Deserialize)]
struct GoldenManifestIndex {
    entries: Vec<GoldenManifestEntry>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7R3GoldenGreenFixture {
    pub contract: String,
    pub golden_five_manifests: bool,
    pub reference_golden_smoke_script: bool,
    pub sync_manifest_index: bool,
    pub settings_golden_green_surface: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7R3GoldenGreenStatus {
    pub contract: String,
    pub golden_five_manifests_ready: bool,
    pub reference_golden_smoke_script_ready: bool,
    pub sync_manifest_index_ready: bool,
    pub settings_golden_green_surface_ready: bool,
    pub reference_golden_manifest_count: usize,
    pub reference_golden_target: usize,
}

fn manifest_index() -> Option<GoldenManifestIndex> {
    const RAW: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/extensions/cpf7-reference-golden-manifests.json"
    ));
    serde_json::from_str(RAW).ok()
}

fn golden_five_manifests_ready() -> bool {
    let golden = cpf7_reference_golden_ids();
    let Some(index) = manifest_index() else {
        return false;
    };
    if index.entries.len() != CPF7_REFERENCE_GOLDEN_COUNT {
        return false;
    }
    let mut ids_ok = true;
    for entry in &index.entries {
        if !golden.iter().any(|g| g == &entry.id) {
            ids_ok = false;
        }
        if !entry.manifest_path.starts_with("extensions/") {
            ids_ok = false;
        }
    }
    ids_ok && golden.len() == CPF7_REFERENCE_GOLDEN_COUNT
}

fn reference_golden_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/run-extensions-reference-golden-smoke.sh"
    ));
    SCRIPT.contains("cpf7_reference_golden_manifests_on_disk")
}

fn sync_manifest_index_ready() -> bool {
    const SYNC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/sync-cpf7-reference-golden-five.mjs"
    ));
    SYNC.contains("cpf7-reference-golden-manifests.json")
        && SYNC.contains("cpf7-reference-golden.json")
}

pub fn cpf7r3_golden_green_fixture() -> Option<Cpf7R3GoldenGreenFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7r3-golden-green-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7r3_golden_green_status() -> Cpf7R3GoldenGreenStatus {
    let fixture = cpf7r3_golden_green_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7R3_GOLDEN_GREEN_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf7R3GoldenGreenFixture) -> bool| fixture.as_ref().is_some_and(flag);
    let count = manifest_index().map(|i| i.entries.len()).unwrap_or(0);
    Cpf7R3GoldenGreenStatus {
        contract,
        golden_five_manifests_ready: ready(|f| f.golden_five_manifests)
            && golden_five_manifests_ready(),
        reference_golden_smoke_script_ready: ready(|f| f.reference_golden_smoke_script)
            && reference_golden_smoke_script_ready(),
        sync_manifest_index_ready: ready(|f| f.sync_manifest_index) && sync_manifest_index_ready(),
        settings_golden_green_surface_ready: ready(|f| f.settings_golden_green_surface),
        reference_golden_manifest_count: count,
        reference_golden_target: CPF7_REFERENCE_GOLDEN_COUNT,
    }
}

pub fn cpf7r3_competitor_contract_ready() -> bool {
    let st = cpf7r3_golden_green_status();
    cpf7r3_golden_green_fixture().is_some_and(|f| f.contract == CPF7R3_GOLDEN_GREEN_CONTRACT)
        && st.golden_five_manifests_ready
        && st.reference_golden_smoke_script_ready
        && st.sync_manifest_index_ready
        && st.settings_golden_green_surface_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7r3_fixture_parses() {
        let f = cpf7r3_golden_green_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7R3_GOLDEN_GREEN_CONTRACT);
    }

    #[test]
    fn cpf7r3_competitor_contract_gate() {
        assert!(cpf7r3_competitor_contract_ready());
    }
}
