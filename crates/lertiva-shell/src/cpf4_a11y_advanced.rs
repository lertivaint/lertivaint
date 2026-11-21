//! CPF-4 Chrome %100 W18 — a11y gelişmiş parity (WCAG AA, VoiceOver tour, yan panel, focus-visible).

use serde::Deserialize;
use std::path::PathBuf;

pub const CPF4_SHELL_CHROME_100_W18_CONTRACT: &str = "cpf4-shell-chrome-100-w18-v1";
pub const CPF4_A11Y_ADVANCED_PARITY_STAMP: &str = "chrome-a11y-advanced-v1";
pub const CPF4_A11Y_WCAG_CONTRACT: &str = "cpf4-a11y-wcag-v1";
pub const CHROME_VOICEOVER_TOUR_STAMP: &str = "shell-keyboard-voiceover-v1";
pub const CPF4_A11Y_FOCUS_VISIBLE_MAP: &str = "shell-focus-visible-map-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4A11yWcagFixture {
    pub contract: String,
    pub wcag_level: String,
    pub voiceover_tour_ready: bool,
    pub focus_visible_map_ready: bool,
    pub side_panel_a11y_wave_ready: bool,
    pub axe_smoke_min_checks: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4A11yAdvancedStatus {
    pub contract: String,
    pub wcag_audit_ready: bool,
    pub voiceover_tour_ready: bool,
    pub side_panel_a11y_ready: bool,
    pub focus_visible_map_ready: bool,
}

pub fn cpf4_a11y_wcag_fixture() -> Option<Cpf4A11yWcagFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4-a11y-wcag-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn wcag_shell_audit_static_ready() -> bool {
    let root = repo_root();
    let html = std::fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).ok();
    let css = std::fs::read_to_string(root.join("apps/explorer-desktop/ui/styles.css")).ok();
    let fixture = cpf4_a11y_wcag_fixture();
    let Some(html) = html else {
        return false;
    };
    let Some(css) = css else {
        return false;
    };
    let Some(f) = fixture else {
        return false;
    };
    f.contract == CPF4_A11Y_WCAG_CONTRACT
        && f.wcag_level == "AA"
        && f.axe_smoke_min_checks >= 5
        && html.contains("lang=")
        && html.contains("<main")
        && html.contains("skip-link")
        && html.contains("role=\"tablist\"")
        && html.contains("chrome-side-panel-announcer")
        && css.contains(":focus-visible")
}

pub fn voiceover_keyboard_tour_ready() -> bool {
    let root = repo_root();
    let spec = std::fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).ok();
    let script = std::fs::read_to_string(root.join("scripts/shell-wcag-voiceover-audit.mjs")).ok();
    let Some(spec) = spec else {
        return false;
    };
    let Some(script) = script else {
        return false;
    };
    spec.contains("init_side_panel_a11y")
        && spec.contains("sync_side_panel_a11y")
        && spec.contains("side-panel-a11y-p32-p35")
        && script.contains(CHROME_VOICEOVER_TOUR_STAMP)
        && script.contains("shell-keyboard-tour")
}

pub fn side_panel_a11y_bundle_ready() -> bool {
    let root = repo_root();
    let chrome =
        std::fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js")).ok();
    let verify =
        std::fs::read_to_string(root.join("scripts/verify-shell-chrome-p36-a11y-wave.mjs")).ok();
    let Some(chrome) = chrome else {
        return false;
    };
    let Some(verify) = verify else {
        return false;
    };
    chrome.contains("syncChromeSidePanelA11y")
        && chrome.contains("initChromeSidePanelA11y")
        && chrome.contains("CHROME_SIDE_PANEL_A11Y_WAVE_ID")
        && verify.contains("side-panel-a11y-p32-p35")
        && cpf4_a11y_wcag_fixture().is_some_and(|f| f.side_panel_a11y_wave_ready)
}

pub fn focus_visible_map_ready() -> bool {
    const CSS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/product-premium.css"
    ));
    const JS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    CSS.contains(".shell-a11y-focus-ring:focus-visible")
        && CSS.contains(".chrome-a11y-audit-chip")
        && JS.contains("initChromeA11yFocusVisibleMap")
        && JS.contains(CPF4_A11Y_FOCUS_VISIBLE_MAP)
        && cpf4_a11y_wcag_fixture().is_some_and(|f| f.focus_visible_map_ready)
}

fn plan_w18_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF4_SHELL_CHROME_100.md"
    ));
    DOC.contains("verify-cpf4-shell-chrome-100-wave18.mjs") && DOC.contains("W18")
}

fn a11y_advanced_w18_js_ready() -> bool {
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
    JS.contains("syncChromeShellChrome100W18Markers")
        && JS.contains("cpf4ShellChromeA11yAdvancedParityPercent")
        && JS.contains("initChromeA11yAuditStatus")
        && JS.contains(CPF4_SHELL_CHROME_100_W18_CONTRACT)
        && JS.contains("data-cpf4-shell-chrome-a11y-advanced-parity-percent")
        && MAIN.contains("shell_a11y_advanced_status")
        && HTML.contains("chrome-a11y-audit-status")
}

fn wcag_automation_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/shell-wcag-voiceover-audit.mjs"
    ));
    SCRIPT.contains(CPF4_A11Y_WCAG_CONTRACT)
        && SCRIPT.contains("verify-shell-chrome-p36-a11y-wave")
        && SCRIPT.contains("run-axe-smoke")
}

pub fn cpf4_shell_chrome_100_w18_ready() -> bool {
    let _ = (
        CPF4_SHELL_CHROME_100_W18_CONTRACT,
        CPF4_A11Y_ADVANCED_PARITY_STAMP,
    );
    crate::cpf4_session_advanced::cpf4_shell_chrome_100_w17_ready()
        && plan_w18_documented()
        && a11y_advanced_w18_js_ready()
        && wcag_automation_script_ready()
        && wcag_shell_audit_static_ready()
        && voiceover_keyboard_tour_ready()
        && side_panel_a11y_bundle_ready()
        && focus_visible_map_ready()
        && crate::cpf4_shell_chrome_100_w1_ready()
        && crate::cpf4_shell_chrome_100_w13_ready()
}

pub fn cpf4_a11y_advanced_status() -> Cpf4A11yAdvancedStatus {
    Cpf4A11yAdvancedStatus {
        contract: CPF4_A11Y_ADVANCED_PARITY_STAMP.into(),
        wcag_audit_ready: wcag_shell_audit_static_ready(),
        voiceover_tour_ready: voiceover_keyboard_tour_ready(),
        side_panel_a11y_ready: side_panel_a11y_bundle_ready(),
        focus_visible_map_ready: focus_visible_map_ready(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w18_wcag_fixture_parses() {
        let f = cpf4_a11y_wcag_fixture().expect("fixture");
        assert_eq!(f.contract, CPF4_A11Y_WCAG_CONTRACT);
    }

    #[test]
    fn w18_static_wcag_audit() {
        assert!(wcag_shell_audit_static_ready());
    }

    #[test]
    fn w18_shell_ready_gate() {
        assert!(
            crate::cpf4_session_advanced::cpf4_shell_chrome_100_w17_ready(),
            "w17"
        );
        assert!(plan_w18_documented(), "plan");
        assert!(a11y_advanced_w18_js_ready(), "js");
        assert!(wcag_automation_script_ready(), "automation");
        assert!(wcag_shell_audit_static_ready(), "static wcag");
        assert!(voiceover_keyboard_tour_ready(), "voiceover");
        assert!(side_panel_a11y_bundle_ready(), "side panel");
        assert!(focus_visible_map_ready(), "focus map");
        assert!(crate::cpf4_shell_chrome_100_w1_ready(), "w1");
        assert!(crate::cpf4_shell_chrome_100_w13_ready(), "w13");
        assert!(cpf4_shell_chrome_100_w18_ready(), "w18 composite");
    }
}
