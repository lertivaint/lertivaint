//! CPF-5 SF-5 — CEF helper release matrix + B3 release blocker.

use serde::{Deserialize, Serialize};

pub const CPF5_SANDBOX_SF5_CEF_RELEASE_CONTRACT: &str = "cpf5-sandbox-sf5-cef-release-v1";
pub const CEF_SUBPROCESS_HELPER_RELEASE_BLOCKER_ENV: &str = "LERTIVAINT_CEF_HELPER_RELEASE_BLOCKER";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxSf5CefReleaseFixture {
    pub contract: String,
    pub release_gate_script: bool,
    pub gha_macos_matrix_hook: bool,
    pub r2_fixture_extended: bool,
    pub b3_release_blocker_doc: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxSf5CefReleaseStatus {
    pub contract: String,
    pub release_gate_script_ready: bool,
    pub gha_macos_matrix_hook_ready: bool,
    pub r2_fixture_extended_ready: bool,
    pub b3_release_blocker_ready: bool,
}

fn release_gate_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf5-cef-helper-release-gate.sh"
    ));
    SCRIPT.contains(CPF5_SANDBOX_SF5_CEF_RELEASE_CONTRACT)
        && SCRIPT.contains("mac-explorer-cpf5-cef-helper-smoke.sh")
        && SCRIPT.contains("stage-macos-cef-for-bundle.sh")
}

fn gha_macos_matrix_hook_ready() -> bool {
    const WF: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.github/workflows/rust-matrix.yml"
    ));
    WF.contains("mac-explorer-cpf5-cef-helper-release-gate.sh")
        && WF.contains("vitrin-macos-unsigned-dmg")
}

fn r2_fixture_extended_ready() -> bool {
    const FIX: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5-sandbox-r2-cef-helper-fixture.json"
    ));
    FIX.contains("release_matrix_arch_tags") && FIX.contains("aarch64")
}

fn b3_release_blocker_ready() -> bool {
    const B3: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-b3-cef-production-smoke.mjs"
    ));
    B3.contains("verify-cpf5-sandbox-sf5-cef-helper-release.mjs")
        && B3.contains("cef_subprocess_helper_ready")
}

pub fn cpf5_sandbox_sf5_cef_release_fixture() -> Option<Cpf5SandboxSf5CefReleaseFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5-sandbox-sf5-cef-release-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf5_sandbox_sf5_cef_release_status() -> Cpf5SandboxSf5CefReleaseStatus {
    let fixture = cpf5_sandbox_sf5_cef_release_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5_SANDBOX_SF5_CEF_RELEASE_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf5SandboxSf5CefReleaseFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf5SandboxSf5CefReleaseStatus {
        contract,
        release_gate_script_ready: ready(|f| f.release_gate_script) && release_gate_script_ready(),
        gha_macos_matrix_hook_ready: ready(|f| f.gha_macos_matrix_hook)
            && gha_macos_matrix_hook_ready(),
        r2_fixture_extended_ready: ready(|f| f.r2_fixture_extended) && r2_fixture_extended_ready(),
        b3_release_blocker_ready: ready(|f| f.b3_release_blocker_doc) && b3_release_blocker_ready(),
    }
}

pub fn cpf5_sandbox_sf5_cef_release_ready() -> bool {
    let st = cpf5_sandbox_sf5_cef_release_status();
    cpf5_sandbox_sf5_cef_release_fixture()
        .is_some_and(|f| f.contract == CPF5_SANDBOX_SF5_CEF_RELEASE_CONTRACT)
        && st.release_gate_script_ready
        && st.gha_macos_matrix_hook_ready
        && st.r2_fixture_extended_ready
        && st.b3_release_blocker_ready
}

/// Release packaging: helper yoksa blok (B3 / SF-5.3).
pub fn cef_subprocess_helper_release_blocker_active(helper_ready: bool) -> bool {
    if helper_ready {
        return false;
    }
    std::env::var(CEF_SUBPROCESS_HELPER_RELEASE_BLOCKER_ENV)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5_sandbox_sf5_fixture_parses() {
        let f = cpf5_sandbox_sf5_cef_release_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5_SANDBOX_SF5_CEF_RELEASE_CONTRACT);
    }

    #[test]
    fn cpf5_sandbox_sf5_release_gate() {
        assert!(cpf5_sandbox_sf5_cef_release_ready());
    }

    #[test]
    fn sf5_release_blocker_defaults_on_missing_helper() {
        std::env::remove_var(CEF_SUBPROCESS_HELPER_RELEASE_BLOCKER_ENV);
        assert!(cef_subprocess_helper_release_blocker_active(false));
        assert!(!cef_subprocess_helper_release_blocker_active(true));
    }
}
