//! CPF-7R-2 — sideload UX + rules digest imza doğrulama + operatör raporu.

use serde::{Deserialize, Serialize};

pub const CPF7R2_SIDELOAD_SIGNATURE_CONTRACT: &str = "cpf7r2-sideload-v1";
pub const CPF7R2_SIDELOAD_ISSUE_TEMPLATE: &str = "extensions-sideload-regression.yml";
pub const CPF7R2_SIDELOAD_REPORT_URL: &str =
    "https://github.com/lertivaint/lertivaint/issues/new?template=extensions-sideload-regression.yml";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7R2SideloadSignatureFixture {
    pub contract: String,
    pub rules_digest_gate: bool,
    pub sideload_panel_bindings: bool,
    pub settings_sideload_surface: bool,
    pub sideload_ops_doc: bool,
    pub github_issue_template: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf7R2SideloadSignatureStatus {
    pub contract: String,
    pub rules_digest_gate_ready: bool,
    pub sideload_panel_bindings_ready: bool,
    pub settings_sideload_surface_ready: bool,
    pub sideload_ops_doc_ready: bool,
    pub github_issue_template_ready: bool,
    pub sideload_report_url: String,
}

fn rules_digest_gate_ready() -> bool {
    const MANIFEST: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-extensions/src/manifest.rs"
    ));
    const EXT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-extensions/src/lib.rs"
    ));
    MANIFEST.contains("pub fn verify_rules_digest")
        && MANIFEST.contains("rules_sha256_hex")
        && EXT.contains("b10_rejects_corrupt_rules_signature")
}

fn sideload_panel_bindings_ready() -> bool {
    const MAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/main.js"
    ));
    for (id, invoke) in [
        ("extensions-apply", "set_extensions_sideload_ack"),
        ("extensions-ack", "set_extensions_sideload_ack"),
        ("extensions-policy-list", "policy_list_extension_entries"),
    ] {
        if !MAIN.contains(id) || !MAIN.contains(invoke) {
            return false;
        }
    }
    true
}

fn github_issue_template_ready() -> bool {
    const TEMPLATE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.github/ISSUE_TEMPLATE/extensions-sideload-regression.yml"
    ));
    TEMPLATE.contains("extension_id")
        && TEMPLATE.contains("rules_sha256_hex")
        && TEMPLATE.contains("shell_fix_wave")
}

fn sideload_ops_doc_ready() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/EXTENSIONS_SIDELOAD_SIGNATURE.md"
    ));
    DOC.contains(CPF7R2_SIDELOAD_SIGNATURE_CONTRACT)
        && DOC.contains(CPF7R2_SIDELOAD_ISSUE_TEMPLATE)
        && DOC.contains("verify_rules_digest")
}

pub fn cpf7r2_sideload_signature_fixture() -> Option<Cpf7R2SideloadSignatureFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf7r2-sideload-signature-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf7r2_sideload_signature_status() -> Cpf7R2SideloadSignatureStatus {
    let fixture = cpf7r2_sideload_signature_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF7R2_SIDELOAD_SIGNATURE_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf7R2SideloadSignatureFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf7R2SideloadSignatureStatus {
        contract,
        rules_digest_gate_ready: ready(|f| f.rules_digest_gate) && rules_digest_gate_ready(),
        sideload_panel_bindings_ready: ready(|f| f.sideload_panel_bindings)
            && sideload_panel_bindings_ready(),
        settings_sideload_surface_ready: ready(|f| f.settings_sideload_surface),
        sideload_ops_doc_ready: ready(|f| f.sideload_ops_doc) && sideload_ops_doc_ready(),
        github_issue_template_ready: ready(|f| f.github_issue_template)
            && github_issue_template_ready(),
        sideload_report_url: CPF7R2_SIDELOAD_REPORT_URL.to_string(),
    }
}

pub fn cpf7r2_competitor_contract_ready() -> bool {
    let st = cpf7r2_sideload_signature_status();
    cpf7r2_sideload_signature_fixture()
        .is_some_and(|f| f.contract == CPF7R2_SIDELOAD_SIGNATURE_CONTRACT)
        && st.rules_digest_gate_ready
        && st.sideload_panel_bindings_ready
        && st.settings_sideload_surface_ready
        && st.sideload_ops_doc_ready
        && st.github_issue_template_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf7r2_fixture_parses() {
        let f = cpf7r2_sideload_signature_fixture().expect("fixture");
        assert_eq!(f.contract, CPF7R2_SIDELOAD_SIGNATURE_CONTRACT);
    }

    #[test]
    fn cpf7r2_competitor_contract_gate() {
        assert!(cpf7r2_competitor_contract_ready());
    }
}
