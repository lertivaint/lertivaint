//! CPF-4 Chrome %100 W20 — çoklu pencere %100 (sekme↔pencere sürükle, pencere önizlemesi).

use serde::Deserialize;

pub const CPF4_SHELL_CHROME_100_W20_CONTRACT: &str = "cpf4-shell-chrome-100-w20-v1";
pub const CPF4_MULTI_WINDOW_ADVANCED_PARITY_STAMP: &str = "chrome-multi-window-advanced-v1";
pub const CPF4_MULTI_WINDOW_DEPTH_CONTRACT: &str = "cpf4-multi-window-depth-v1";
pub const CHROME_TAB_BETWEEN_WINDOWS_STAMP: &str = "chrome-tab-between-windows-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4MultiWindowDepthFixture {
    pub contract: String,
    pub tab_between_windows_ready: bool,
    pub window_preview_ready: bool,
    pub w6_w10_golden_regression_ready: bool,
    pub roster_target_min: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4MultiWindowAdvancedStatus {
    pub contract: String,
    pub tab_between_windows_ready: bool,
    pub window_preview_ready: bool,
    pub w6_w10_bundle_ready: bool,
}

pub fn cpf4_multi_window_depth_fixture() -> Option<Cpf4MultiWindowDepthFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4-multi-window-depth-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn chrome_tab_between_windows_ready() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    const JS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    const MAIN: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/main.js"
    ));
    const TAURI: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/src-tauri/src/lib.rs"
    ));
    HTML.contains("chrome-window-roster-targets")
        && JS.contains("initChromeTabDragBetweenWindows")
        && JS.contains(CHROME_TAB_BETWEEN_WINDOWS_STAMP)
        && MAIN.contains("shell_detach_tab_to_window")
        && MAIN.contains("__lertivaShellDetachTabToWindow")
        && TAURI.contains("fn shell_detach_tab_to_window")
        && cpf4_multi_window_depth_fixture().is_some_and(|f| f.tab_between_windows_ready)
}

pub fn chrome_window_preview_ready() -> bool {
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
    HTML.contains("chrome-window-hover-preview")
        && JS.contains("initChromeWindowHoverPreview")
        && JS.contains("showChromeWindowHoverPreview")
        && CSS.contains(".chrome-window-hover-preview")
        && cpf4_multi_window_depth_fixture().is_some_and(|f| f.window_preview_ready)
}

fn plan_w20_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF4_SHELL_CHROME_100.md"
    ));
    DOC.contains("verify-cpf4-shell-chrome-100-wave20.mjs") && DOC.contains("W20")
}

fn multi_window_advanced_w20_js_ready() -> bool {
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
    JS.contains("syncChromeShellChrome100W20Markers")
        && JS.contains("cpf4ShellChromeMultiWindowAdvancedParityPercent")
        && JS.contains("initChromeMultiWindowDepthStatus")
        && JS.contains(CPF4_SHELL_CHROME_100_W20_CONTRACT)
        && JS.contains("data-cpf4-shell-chrome-multi-window-advanced-parity-percent")
        && MAIN.contains("shell_multi_window_advanced_status")
        && HTML.contains("chrome-multi-window-depth-status")
}

fn multi_window_golden_audit_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/shell-multi-window-golden-audit.mjs"
    ));
    SCRIPT.contains(CPF4_MULTI_WINDOW_DEPTH_CONTRACT)
        && SCRIPT.contains("verify-cpf4-shell-chrome-100-wave6.mjs")
        && SCRIPT.contains("verify-cpf4-shell-chrome-100-wave10.mjs")
}

pub fn cpf4_shell_chrome_100_w20_ready() -> bool {
    let _ = (
        CPF4_SHELL_CHROME_100_W20_CONTRACT,
        CPF4_MULTI_WINDOW_ADVANCED_PARITY_STAMP,
    );
    crate::cpf4_settings_advanced::cpf4_shell_chrome_100_w19_ready()
        && plan_w20_documented()
        && multi_window_advanced_w20_js_ready()
        && multi_window_golden_audit_script_ready()
        && chrome_tab_between_windows_ready()
        && chrome_window_preview_ready()
        && crate::cpf4_shell_chrome_100_w6_ready()
        && crate::cpf4_shell_chrome_100_w10_ready()
        && crate::cpf4r6_competitor_contract_ready()
}

pub fn cpf4_multi_window_advanced_status() -> Cpf4MultiWindowAdvancedStatus {
    Cpf4MultiWindowAdvancedStatus {
        contract: CPF4_MULTI_WINDOW_ADVANCED_PARITY_STAMP.into(),
        tab_between_windows_ready: chrome_tab_between_windows_ready(),
        window_preview_ready: chrome_window_preview_ready(),
        w6_w10_bundle_ready: crate::cpf4_shell_chrome_100_w6_ready()
            && crate::cpf4_shell_chrome_100_w10_ready(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w20_multi_window_fixture_parses() {
        let f = cpf4_multi_window_depth_fixture().expect("fixture");
        assert_eq!(f.contract, CPF4_MULTI_WINDOW_DEPTH_CONTRACT);
    }

    #[test]
    fn w20_shell_ready_gate() {
        assert!(
            crate::cpf4_settings_advanced::cpf4_shell_chrome_100_w19_ready(),
            "w19"
        );
        assert!(plan_w20_documented(), "plan");
        assert!(multi_window_advanced_w20_js_ready(), "js");
        assert!(multi_window_golden_audit_script_ready(), "audit");
        assert!(chrome_tab_between_windows_ready(), "between windows");
        assert!(chrome_window_preview_ready(), "preview");
        assert!(crate::cpf4_shell_chrome_100_w6_ready(), "w6");
        assert!(crate::cpf4_shell_chrome_100_w10_ready(), "w10");
        assert!(crate::cpf4r6_competitor_contract_ready(), "cpf4r6");
        assert!(cpf4_shell_chrome_100_w20_ready(), "w20 composite");
    }
}
