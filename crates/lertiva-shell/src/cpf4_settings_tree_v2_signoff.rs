//! CPF-4 Chrome settings tree v2 program kapanışı (S0…S6).

use serde::Serialize;

pub const CPF4_SETTINGS_TREE_V2_PROGRAM_CONTRACT: &str = "cpf4-settings-tree-v2-program-v1";
pub const CPF4_SETTINGS_TREE_V2_PROGRAM_LAST_WAVE: &str =
    "0.0.139-cpf4-settings-tree-v2-program-signoff-7ba5";
pub const CPF4_SETTINGS_TREE_V2_PROGRAM_PHASES: usize = 7;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4SettingsTreeV2ProgramStatus {
    pub contract: String,
    pub program_verify_ready: bool,
    pub tree_stamps_ready: bool,
    pub no_tree_placeholder_ready: bool,
    pub settings_tree_v2_program_ready: bool,
    pub settings_tree_v2_program_last_wave: String,
    pub settings_tree_v2_phase_count: usize,
}

fn tree_stamps_html_ready() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    [
        r#"data-cpf4-settings-tree-v2-skeleton="shell-settings-tree-v2-skeleton-v1""#,
        r#"data-cpf4-settings-tree-v2-s1="cpf4-settings-tree-v2-s1""#,
        r#"data-cpf4-settings-tree-v2-s2="cpf4-settings-tree-v2-s2-privacy""#,
        r#"data-cpf4-settings-tree-v2-s3="cpf4-settings-tree-v2-s3-account-autofill""#,
        r#"data-cpf4-settings-tree-v2-s4="cpf4-settings-tree-v2-s4-languages""#,
        r#"data-cpf4-settings-tree-v2-s5="cpf4-settings-tree-v2-s5-misc""#,
        r#"data-cpf4-settings-tree-v2-s6="cpf4-settings-tree-v2-s6-accessibility""#,
    ]
    .iter()
    .all(|needle| HTML.contains(needle))
}

fn no_settings_tree_placeholder_ready() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    !HTML.contains("shell-settings-tree-v2-placeholder-body")
}

fn program_verify_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/verify-cpf4-settings-tree-v2-program-signoff.mjs"
    ));
    [
        "verify-cpf4-settings-tree-v2-skeleton.mjs",
        "verify-cpf4-settings-tree-v2-s1-split.mjs",
        "verify-cpf4-settings-tree-v2-s2-privacy.mjs",
        "verify-cpf4-settings-tree-v2-s3-account-autofill.mjs",
        "verify-cpf4-settings-tree-v2-s4-languages.mjs",
        "verify-cpf4-settings-tree-v2-s5-misc.mjs",
        "verify-cpf4-settings-tree-v2-s6-accessibility.mjs",
        CPF4_SETTINGS_TREE_V2_PROGRAM_CONTRACT,
    ]
    .into_iter()
    .all(|needle| SCRIPT.contains(needle))
}

fn shell_js_signoff_ready() -> bool {
    const JS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    const MAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/main.js"
    ));
    JS.contains("initChromeSettingsTreeV2ProgramSignoff")
        && JS.contains("CHROME_SETTINGS_TREE_V2_PROGRAM_STAMP")
        && MAIN.contains("CHROME_SETTINGS_TREE_V2_PROGRAM_CONTRACT")
        && MAIN.contains("shell_cpf4_settings_tree_v2_program_status")
}

pub fn cpf4_settings_tree_v2_program_ready() -> bool {
    crate::cpf4_settings_advanced::chrome_settings_tree_manifest_ready()
        && tree_stamps_html_ready()
        && no_settings_tree_placeholder_ready()
        && program_verify_script_ready()
        && shell_js_signoff_ready()
}

pub fn cpf4_settings_tree_v2_program_status() -> Cpf4SettingsTreeV2ProgramStatus {
    let verify = program_verify_script_ready();
    let stamps = tree_stamps_html_ready();
    let placeholder = no_settings_tree_placeholder_ready();
    let ready = cpf4_settings_tree_v2_program_ready();
    Cpf4SettingsTreeV2ProgramStatus {
        contract: CPF4_SETTINGS_TREE_V2_PROGRAM_CONTRACT.into(),
        program_verify_ready: verify,
        tree_stamps_ready: stamps,
        no_tree_placeholder_ready: placeholder,
        settings_tree_v2_program_ready: ready,
        settings_tree_v2_program_last_wave: CPF4_SETTINGS_TREE_V2_PROGRAM_LAST_WAVE.into(),
        settings_tree_v2_phase_count: CPF4_SETTINGS_TREE_V2_PROGRAM_PHASES,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_tree_v2_program_gate() {
        assert!(tree_stamps_html_ready(), "tree stamps");
        assert!(no_settings_tree_placeholder_ready(), "no placeholder");
        assert!(program_verify_script_ready(), "verify script");
        assert!(shell_js_signoff_ready(), "shell js");
        assert!(cpf4_settings_tree_v2_program_ready(), "program ready");
    }
}
