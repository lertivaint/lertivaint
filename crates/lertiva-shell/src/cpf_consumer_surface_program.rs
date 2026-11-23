//! CPF-4 ürün + CPF-5…12 tüketici Ayarlar yüzeyi — program kapanışı.

use serde::{Deserialize, Serialize};

pub const CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT: &str = "cpf-consumer-surface-program-v1";
pub const CPF_CONSUMER_SURFACE_PHASE_COUNT: usize = 9;
pub const CPF_CONSUMER_SURFACE_PROGRAM_LAST_WAVE: &str =
    "0.0.128-cpfshellb2programkapanis-program-signoff";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfConsumerSurfaceProgramFixture {
    pub contract: String,
    pub program_parity_gate: bool,
    pub consumer_shell_chrome: bool,
    pub consumer_boot_markers: bool,
    pub consumer_r1_chain: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct CpfConsumerSurfaceProgramStatus {
    pub contract: String,
    pub program_parity_gate_ready: bool,
    pub consumer_surface_program_ready: bool,
    pub consumer_surface_phase_count: usize,
    pub cpf4_product_consumer_ready: bool,
    pub cpf5_through_cpf12_consumer_ready: bool,
    pub consumer_shell_chrome_ready: bool,
    pub consumer_boot_markers_ready: bool,
    pub consumer_r1_chain_ready: bool,
    pub consumer_surface_last_wave: String,
}

pub fn cpf_consumer_surface_program_fixture() -> Option<CpfConsumerSurfaceProgramFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf-consumer-surface-program-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

const CONSUMER_SURFACES: &[&str] = &[
    "cpf4-product-consumer-shell-v1",
    "cpf5-sandbox-consumer-surface-v1",
    "cpf6-web-compat-consumer-surface-v1",
    "cpf7-extensions-consumer-surface-v1",
    "cpf8-devtools-consumer-surface-v1",
    "cpf9-sync-consumer-surface-v1",
    "cpf10-distribution-consumer-surface-v1",
    "cpf11-lertiva-consumer-surface-v1",
    "cpf12-mobile-consumer-surface-v1",
];

fn consumer_shell_chrome_ready() -> bool {
    const JS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    CONSUMER_SURFACES.iter().all(|s| JS.contains(s))
        && JS.contains("syncProductShellConsumerChrome")
        && JS.contains("pushCpf5SandboxSettingsLines")
        && JS.contains("pushCpf12MobileSettingsLines")
}

fn consumer_boot_markers_ready() -> bool {
    const JS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/main.js"
    ));
    JS.contains("cpf4-shell-boot-chain-v1")
        && (5..=12).all(|n| JS.contains(&format!("cpf{n}-shell-boot-parity-v1")))
        && JS.contains("cpfConsumerSurfaceBootReady")
}

fn consumer_r1_chain_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf-consumer-surface-program.mjs"
    ));
    let scripts = [
        "verify-cpf5-sandbox-r1-macos-ui.mjs",
        "verify-cpf6-web-compat-r1-macos-ui.mjs",
        "verify-cpf7-extensions-r1-macos-ui.mjs",
        "verify-cpf8-devtools-r1-macos-ui.mjs",
        "verify-cpf9-sync-r1-macos-ui.mjs",
        "verify-cpf10-distribution-r1-macos-ui.mjs",
        "verify-cpf11-lertiva-r1-macos-ui.mjs",
        "verify-cpf12-mobile-r1-macos-ui.mjs",
    ];
    scripts.iter().all(|s| SCRIPT.contains(s))
        && crate::cpf5r1_competitor_contract_ready()
        && crate::cpf6_web_compat_r1_field_ready()
        && crate::cpf7_extensions_r1_field_ready()
        && crate::cpf8_devtools_r1_field_ready()
        && crate::cpf9_sync_r1_field_ready()
        && crate::cpf10_distribution_r1_field_ready()
        && crate::cpf11_lertiva_r1_field_ready()
        && crate::cpf12_mobile_r1_field_ready()
}

pub fn cpf_consumer_surface_program_status() -> CpfConsumerSurfaceProgramStatus {
    let fixture = cpf_consumer_surface_program_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT.to_string());
    let ready = |flag: fn(&CpfConsumerSurfaceProgramFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    let consumer_shell_chrome_ready =
        ready(|f| f.consumer_shell_chrome) && consumer_shell_chrome_ready();
    let consumer_boot_markers_ready =
        ready(|f| f.consumer_boot_markers) && consumer_boot_markers_ready();
    let consumer_r1_chain_ready =
        ready(|f| f.consumer_r1_chain) && consumer_r1_chain_ready();
    let cpf4_product_consumer_ready = consumer_shell_chrome_ready;
    let cpf5_through_cpf12_consumer_ready =
        consumer_shell_chrome_ready && consumer_r1_chain_ready;
    let consumer_surface_program_ready = ready(|f| f.program_parity_gate)
        && cpf4_product_consumer_ready
        && cpf5_through_cpf12_consumer_ready
        && consumer_boot_markers_ready
        && consumer_r1_chain_ready;
    CpfConsumerSurfaceProgramStatus {
        contract,
        program_parity_gate_ready: ready(|f| f.program_parity_gate),
        consumer_surface_program_ready,
        consumer_surface_phase_count: CPF_CONSUMER_SURFACE_PHASE_COUNT,
        cpf4_product_consumer_ready,
        cpf5_through_cpf12_consumer_ready,
        consumer_shell_chrome_ready,
        consumer_boot_markers_ready,
        consumer_r1_chain_ready,
        consumer_surface_last_wave: CPF_CONSUMER_SURFACE_PROGRAM_LAST_WAVE.to_string(),
    }
}

pub fn cpf_consumer_surface_program_ready() -> bool {
    let st = cpf_consumer_surface_program_status();
    cpf_consumer_surface_program_fixture()
        .is_some_and(|f| f.contract == CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT)
        && st.consumer_surface_program_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf_consumer_surface_fixture_parses() {
        let f = cpf_consumer_surface_program_fixture().expect("fixture");
        assert_eq!(f.contract, CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT);
    }

    #[test]
    fn cpf_consumer_surface_program_gate() {
        assert!(cpf_consumer_surface_program_ready());
    }
}