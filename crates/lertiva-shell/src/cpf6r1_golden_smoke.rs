//! CPF-6R-1 — golden canlı URL smoke (Mac bundled) + ayarlar motor kısayolları.

use serde::{Deserialize, Serialize};

pub const CPF6R1_GOLDEN_SMOKE_CONTRACT: &str = "cpf6r1-golden-smoke-v1";
pub const CPF6R1_GOLDEN_SMOKE_MIN_URLS: usize = 10;
pub const CPF6R1_GOLDEN_ANCHOR_HOSTS: &[&str] = &["example.com", "www.google.com"];

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6R1GoldenSmokeFixture {
    pub contract: String,
    pub golden_smoke_script: bool,
    pub anchor_urls_present: bool,
    pub settings_golden_smoke_links: bool,
    pub min_golden_url_count: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf6R1GoldenSmokeStatus {
    pub contract: String,
    pub golden_smoke_script_ready: bool,
    pub golden_smoke_anchor_ready: bool,
    pub settings_golden_smoke_links_ready: bool,
    pub golden_smoke_url_count: usize,
    pub golden_smoke_min_urls: usize,
}

fn golden_live_urls() -> Vec<String> {
    const RAW: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/web-compat/cpf6-golden-live-urls.json"
    ));
    #[derive(Deserialize)]
    struct Golden {
        urls: Vec<String>,
    }
    serde_json::from_str::<Golden>(RAW)
        .map(|g| g.urls)
        .unwrap_or_default()
}

fn golden_smoke_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-golden-url-smoke.sh"
    ));
    SCRIPT.contains("cpf6-golden-live-urls.json")
        && SCRIPT.contains("mac-explorer-bundled-renderer-smoke.sh")
}

fn golden_smoke_anchor_ready(urls: &[String]) -> bool {
    CPF6R1_GOLDEN_ANCHOR_HOSTS.iter().all(|host| {
        urls.iter()
            .any(|u| u.contains(host) || u.contains(&format!("//{host}")))
    })
}

pub fn cpf6r1_golden_smoke_fixture() -> Option<Cpf6R1GoldenSmokeFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf6r1-golden-smoke-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf6r1_golden_smoke_status() -> Cpf6R1GoldenSmokeStatus {
    let fixture = cpf6r1_golden_smoke_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF6R1_GOLDEN_SMOKE_CONTRACT.to_string());
    let urls = golden_live_urls();
    let ready = |flag: fn(&Cpf6R1GoldenSmokeFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf6R1GoldenSmokeStatus {
        contract,
        golden_smoke_script_ready: ready(|f| f.golden_smoke_script) && golden_smoke_script_ready(),
        golden_smoke_anchor_ready: ready(|f| f.anchor_urls_present)
            && golden_smoke_anchor_ready(&urls),
        settings_golden_smoke_links_ready: ready(|f| f.settings_golden_smoke_links),
        golden_smoke_url_count: urls.len(),
        golden_smoke_min_urls: CPF6R1_GOLDEN_SMOKE_MIN_URLS,
    }
}

pub fn cpf6r1_competitor_contract_ready() -> bool {
    let st = cpf6r1_golden_smoke_status();
    let urls = golden_live_urls();
    cpf6r1_golden_smoke_fixture().is_some_and(|f| f.contract == CPF6R1_GOLDEN_SMOKE_CONTRACT)
        && st.golden_smoke_script_ready
        && st.golden_smoke_anchor_ready
        && st.settings_golden_smoke_links_ready
        && urls.len() >= CPF6R1_GOLDEN_SMOKE_MIN_URLS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf6r1_fixture_parses() {
        let f = cpf6r1_golden_smoke_fixture().expect("fixture");
        assert_eq!(f.contract, CPF6R1_GOLDEN_SMOKE_CONTRACT);
    }

    #[test]
    fn cpf6r1_competitor_contract_gate() {
        assert!(cpf6r1_competitor_contract_ready());
    }
}
