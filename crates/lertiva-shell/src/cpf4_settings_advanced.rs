//! CPF-4 Chrome %100 W19 — profil/ayar derinliği %100 (Chrome ölçeği sync, görünüm, tam ayar ağacı).

use serde::Deserialize;

pub const CPF4_SHELL_CHROME_100_W19_CONTRACT: &str = "cpf4-shell-chrome-100-w19-v1";
pub const CPF4_SETTINGS_ADVANCED_PARITY_STAMP: &str = "chrome-settings-advanced-v1";
pub const CPF4_SETTINGS_DEPTH_CONTRACT: &str = "cpf4-settings-depth-v1";
pub const CHROME_SETTINGS_TREE_MANIFEST_STAMP: &str = "shell-settings-tree-manifest-v2";
pub const CHROME_SETTINGS_TREE_V2_SKELETON_STAMP: &str = "shell-settings-tree-v2-skeleton-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4SettingsDepthFixture {
    pub contract: String,
    pub chrome_sync_scale_ready: bool,
    pub appearance_chrome_scale_ready: bool,
    pub settings_tree_category_min: usize,
    pub w5_w9_regression_ready: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4SettingsAdvancedStatus {
    pub contract: String,
    pub chrome_sync_scale_ready: bool,
    pub appearance_chrome_scale_ready: bool,
    pub settings_tree_manifest_ready: bool,
    pub w5_w9_bundle_ready: bool,
}

pub fn cpf4_settings_depth_fixture() -> Option<Cpf4SettingsDepthFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4-settings-depth-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn chrome_sync_scale_settings_ready() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    const JS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    const CSS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/product-premium.css"
    ));
    HTML.contains("shell-settings-sync-group")
        && HTML.contains("settings-sync-bookmarks")
        && HTML.contains("settings-sync-open-tabs")
        && HTML.contains("data-cpf4-chrome-sync-scale")
        && JS.contains("initChromeSettingsSyncChromeScale")
        && JS.contains("CHROME_SYNC_SCALE_STAMP")
        && CSS.contains(".shell-settings-sync-group")
        && cpf4_settings_depth_fixture().is_some_and(|f| f.chrome_sync_scale_ready)
}

pub fn chrome_appearance_scale_ready() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    const JS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    HTML.contains("settings-chrome-ui-scale")
        && HTML.contains("settings-chrome-theme")
        && HTML.contains("shell-settings-appearance-group")
        && JS.contains("initChromeSettingsAppearanceDepth")
        && cpf4_settings_depth_fixture().is_some_and(|f| f.appearance_chrome_scale_ready)
}

pub fn chrome_settings_tree_manifest_ready() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    const JS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    let min = cpf4_settings_depth_fixture()
        .map(|f| f.settings_tree_category_min)
        .unwrap_or(9);
    HTML.contains("shell-settings-tree-manifest")
        && HTML.contains("shell-settings-languages-group")
        && HTML.contains("shell-settings-system-group")
        && HTML.contains("shell-settings-search-engine-group")
        && HTML.contains("data-cpf4-settings-tree-v2-skeleton")
        && JS.contains("initChromeSettingsAdvancedTree")
        && JS.contains(CHROME_SETTINGS_TREE_MANIFEST_STAMP)
        && JS.contains(CHROME_SETTINGS_TREE_V2_SKELETON_STAMP)
        && JS.contains("CHROME_SETTINGS_TREE_IDS")
        && nav_category_count_html(HTML) >= min
}

fn nav_category_count_html(html: &str) -> usize {
    html.matches("shell-settings-category-btn").count()
}

fn plan_w19_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF4_SHELL_CHROME_100.md"
    ));
    DOC.contains("verify-cpf4-shell-chrome-100-wave19.mjs") && DOC.contains("W19")
}

fn settings_advanced_w19_js_ready() -> bool {
    const JS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    const MAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/main.js"
    ));
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    JS.contains("syncChromeShellChrome100W19Markers")
        && JS.contains("cpf4ShellChromeSettingsAdvancedParityPercent")
        && JS.contains("initChromeSettingsDepthStatus")
        && JS.contains(CPF4_SHELL_CHROME_100_W19_CONTRACT)
        && JS.contains("data-cpf4-shell-chrome-settings-advanced-parity-percent")
        && MAIN.contains("shell_settings_advanced_status")
        && HTML.contains("chrome-settings-depth-status")
}

fn settings_depth_audit_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/shell-settings-chrome-depth-audit.mjs"
    ));
    SCRIPT.contains(CPF4_SETTINGS_DEPTH_CONTRACT)
        && SCRIPT.contains("verify-cpf4-shell-chrome-100-wave5.mjs")
        && SCRIPT.contains("verify-cpf4-shell-chrome-100-wave9.mjs")
}

pub fn cpf4_shell_chrome_100_w19_ready() -> bool {
    let _ = (
        CPF4_SHELL_CHROME_100_W19_CONTRACT,
        CPF4_SETTINGS_ADVANCED_PARITY_STAMP,
    );
    crate::cpf4_a11y_advanced::cpf4_shell_chrome_100_w18_ready()
        && plan_w19_documented()
        && settings_advanced_w19_js_ready()
        && settings_depth_audit_script_ready()
        && chrome_sync_scale_settings_ready()
        && chrome_appearance_scale_ready()
        && chrome_settings_tree_manifest_ready()
        && crate::cpf4_shell_chrome_100_w5_ready()
        && crate::cpf4_shell_chrome_100_w9_ready()
        && crate::cpf4r4_competitor_contract_ready()
}

pub fn cpf4_settings_advanced_status() -> Cpf4SettingsAdvancedStatus {
    Cpf4SettingsAdvancedStatus {
        contract: CPF4_SETTINGS_ADVANCED_PARITY_STAMP.into(),
        chrome_sync_scale_ready: chrome_sync_scale_settings_ready(),
        appearance_chrome_scale_ready: chrome_appearance_scale_ready(),
        settings_tree_manifest_ready: chrome_settings_tree_manifest_ready(),
        w5_w9_bundle_ready: crate::cpf4_shell_chrome_100_w5_ready()
            && crate::cpf4_shell_chrome_100_w9_ready(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w19_settings_fixture_parses() {
        let f = cpf4_settings_depth_fixture().expect("fixture");
        assert_eq!(f.contract, CPF4_SETTINGS_DEPTH_CONTRACT);
        assert!(f.settings_tree_category_min >= 9);
    }

    #[test]
    fn w19_shell_ready_gate() {
        assert!(
            crate::cpf4_a11y_advanced::cpf4_shell_chrome_100_w18_ready(),
            "w18"
        );
        assert!(plan_w19_documented(), "plan");
        assert!(settings_advanced_w19_js_ready(), "js");
        assert!(settings_depth_audit_script_ready(), "audit script");
        assert!(chrome_sync_scale_settings_ready(), "sync");
        assert!(chrome_appearance_scale_ready(), "appearance");
        assert!(chrome_settings_tree_manifest_ready(), "tree");
        assert!(crate::cpf4_shell_chrome_100_w5_ready(), "w5");
        assert!(crate::cpf4_shell_chrome_100_w9_ready(), "w9");
        assert!(crate::cpf4r4_competitor_contract_ready(), "cpf4r4");
        assert!(cpf4_shell_chrome_100_w19_ready(), "w19 composite");
    }
}
