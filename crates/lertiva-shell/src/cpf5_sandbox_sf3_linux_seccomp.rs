//! CPF-5 SF-3 — Linux seccomp BPF üretim yolu.

use serde::{Deserialize, Serialize};

pub const CPF5_SANDBOX_SF3_LINUX_SECCOMP_CONTRACT: &str = "cpf5-sandbox-sf3-linux-seccomp-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxSf3LinuxSeccompFixture {
    pub contract: String,
    pub linux_seccomp_module: bool,
    pub renderer_attach_hook: bool,
    pub field_tier_linux_seccomp: bool,
    pub b4_doc_v1_attach: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf5SandboxSf3LinuxSeccompStatus {
    pub contract: String,
    pub linux_seccomp_module_ready: bool,
    pub renderer_attach_hook_ready: bool,
    pub field_tier_linux_seccomp_ready: bool,
    pub b4_doc_v1_attach_ready: bool,
}

fn linux_seccomp_module_ready() -> bool {
    const RS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-core/src/linux_seccomp.rs"
    ));
    RS.contains("try_apply_linux_renderer_seccomp")
        && RS.contains("PR_SET_NO_NEW_PRIVS")
        && RS.contains("linux_seccomp_production_requested")
}

fn renderer_attach_hook_ready() -> bool {
    const RS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-renderer/src/lib.rs"
    ));
    RS.contains("try_apply_linux_renderer_seccomp")
}

fn field_tier_linux_seccomp_ready() -> bool {
    const RS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/lertiva-core/src/sandbox.rs"
    ));
    RS.contains("linux_seccomp_production")
}

fn b4_doc_v1_attach_ready() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/SANDBOX_SECCOMP_LINUX.md"
    ));
    DOC.contains("bpf-renderer-minimal") && DOC.contains("explorer-renderer")
}

pub fn cpf5_sandbox_sf3_linux_seccomp_fixture() -> Option<Cpf5SandboxSf3LinuxSeccompFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf5-sandbox-sf3-linux-seccomp-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf5_sandbox_sf3_linux_seccomp_status() -> Cpf5SandboxSf3LinuxSeccompStatus {
    let fixture = cpf5_sandbox_sf3_linux_seccomp_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF5_SANDBOX_SF3_LINUX_SECCOMP_CONTRACT.to_string());
    let ready =
        |flag: fn(&Cpf5SandboxSf3LinuxSeccompFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf5SandboxSf3LinuxSeccompStatus {
        contract,
        linux_seccomp_module_ready: ready(|f| f.linux_seccomp_module)
            && linux_seccomp_module_ready(),
        renderer_attach_hook_ready: ready(|f| f.renderer_attach_hook)
            && renderer_attach_hook_ready(),
        field_tier_linux_seccomp_ready: ready(|f| f.field_tier_linux_seccomp)
            && field_tier_linux_seccomp_ready(),
        b4_doc_v1_attach_ready: ready(|f| f.b4_doc_v1_attach) && b4_doc_v1_attach_ready(),
    }
}

pub fn cpf5_sandbox_sf3_linux_seccomp_ready() -> bool {
    let st = cpf5_sandbox_sf3_linux_seccomp_status();
    cpf5_sandbox_sf3_linux_seccomp_fixture()
        .is_some_and(|f| f.contract == CPF5_SANDBOX_SF3_LINUX_SECCOMP_CONTRACT)
        && st.linux_seccomp_module_ready
        && st.renderer_attach_hook_ready
        && st.field_tier_linux_seccomp_ready
        && st.b4_doc_v1_attach_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf5_sandbox_sf3_fixture_parses() {
        let f = cpf5_sandbox_sf3_linux_seccomp_fixture().expect("fixture");
        assert_eq!(f.contract, CPF5_SANDBOX_SF3_LINUX_SECCOMP_CONTRACT);
    }

    #[test]
    fn cpf5_sandbox_sf3_linux_seccomp_gate() {
        assert!(cpf5_sandbox_sf3_linux_seccomp_ready());
    }
}
