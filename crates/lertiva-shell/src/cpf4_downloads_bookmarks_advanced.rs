//! CPF-4 Chrome %100 W21 — indirme rafı + yer imi çubuğu %100 (4.3–4.4 derinlik).

use serde::Deserialize;

pub const CPF4_SHELL_CHROME_100_W21_CONTRACT: &str = "cpf4-shell-chrome-100-w21-v1";
pub const CPF4_DOWNLOADS_BOOKMARKS_ADVANCED_PARITY_STAMP: &str =
    "chrome-downloads-bookmarks-advanced-v1";
pub const CPF4_DOWNLOADS_BOOKMARKS_DEPTH_CONTRACT: &str = "cpf4-downloads-bookmarks-depth-v1";
pub const CHROME_DOWNLOAD_SHELF_DEPTH_STAMP: &str = "chrome-download-shelf-depth-v1";

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4DownloadsBookmarksDepthFixture {
    pub contract: String,
    pub download_shelf_chrome_depth_ready: bool,
    pub bookmark_bar_firefox_depth_ready: bool,
    pub cpf4_3_4_regression_ready: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4DownloadsBookmarksAdvancedStatus {
    pub contract: String,
    pub download_shelf_depth_ready: bool,
    pub bookmark_bar_depth_ready: bool,
    pub cpf4_3_4_bundle_ready: bool,
}

pub fn cpf4_downloads_bookmarks_depth_fixture() -> Option<Cpf4DownloadsBookmarksDepthFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4-downloads-bookmarks-depth-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn chrome_download_shelf_depth_ready() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    const CHROME: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    const CSS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/product-premium.css"
    ));
    HTML.contains("download-shelf-summary")
        && CHROME.contains("formatChromeDownloadBytes")
        && CHROME.contains("download-row-meta")
        && CHROME.contains("syncChromeDownloadShelfToolbarSummary")
        && CHROME.contains(CHROME_DOWNLOAD_SHELF_DEPTH_STAMP)
        && CHROME.contains("initChromeDownloadShelfDepth")
        && CSS.contains(".download-row-meta")
        && CSS.contains(".download-shelf-summary")
        && cpf4_downloads_bookmarks_depth_fixture()
            .is_some_and(|f| f.download_shelf_chrome_depth_ready)
}

pub fn chrome_bookmark_bar_depth_ready() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    const CHROME: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    const CSS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/product-premium.css"
    ));
    (HTML.contains("chrome-bookmarks-all") || HTML.contains("data-cpf4-chrome-bookmarks-all-slot"))
        && CHROME.contains("initChromeBookmarkBarDepth")
        && CHROME.contains("chrome-bookmark-folder-chevron")
        && CHROME.contains("ensureChromeBookmarksAllButton")
        && CSS.contains(".chrome-bookmarks-all")
        && CSS.contains(".chrome-bookmark-folder-chevron")
        && cpf4_downloads_bookmarks_depth_fixture()
            .is_some_and(|f| f.bookmark_bar_firefox_depth_ready)
}

fn plan_w21_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF4_SHELL_CHROME_100.md"
    ));
    DOC.contains("verify-cpf4-shell-chrome-100-wave21.mjs") && DOC.contains("W21")
}

fn downloads_bookmarks_advanced_w21_js_ready() -> bool {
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
    JS.contains("syncChromeShellChrome100W21Markers")
        && JS.contains("cpf4ShellChromeDownloadsBookmarksAdvancedParityPercent")
        && JS.contains("initChromeDownloadsBookmarksDepthStatus")
        && JS.contains(CPF4_SHELL_CHROME_100_W21_CONTRACT)
        && JS.contains("data-cpf4-shell-chrome-downloads-bookmarks-advanced-parity-percent")
        && MAIN.contains("shell_downloads_bookmarks_advanced_status")
        && JS.contains("PRODUCT_DOWNLOADS_HOME")
        && JS.contains("syncChromeDownloadsPageIframe")
        && HTML.contains("chrome-downloads-bookmarks-depth-status")
        && HTML.contains("downloads.html")
}

fn downloads_bookmarks_field_audit_script_ready() -> bool {
    const SCRIPT: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/shell-downloads-bookmarks-field-audit.mjs"
    ));
    SCRIPT.contains(CPF4_DOWNLOADS_BOOKMARKS_DEPTH_CONTRACT)
        && SCRIPT.contains("verify-cpf4-shell-chrome-100-wave7.mjs")
        && SCRIPT.contains("verify-cpf4-download-shelf.mjs")
        && SCRIPT.contains("verify-cpf4-bookmark-folder-dnd.mjs")
}

pub fn cpf4_shell_chrome_100_w21_ready() -> bool {
    let _ = (
        CPF4_SHELL_CHROME_100_W21_CONTRACT,
        CPF4_DOWNLOADS_BOOKMARKS_ADVANCED_PARITY_STAMP,
    );
    crate::cpf4_multi_window_advanced::cpf4_shell_chrome_100_w20_ready()
        && plan_w21_documented()
        && downloads_bookmarks_advanced_w21_js_ready()
        && downloads_bookmarks_field_audit_script_ready()
        && chrome_download_shelf_depth_ready()
        && chrome_bookmark_bar_depth_ready()
        && crate::cpf4_shell_chrome_100_w7_ready()
        && crate::cpf4_download_shelf_contract_ready()
        && crate::cpf4_bookmark_dnd_contract_ready()
}

pub fn cpf4_downloads_bookmarks_advanced_status() -> Cpf4DownloadsBookmarksAdvancedStatus {
    Cpf4DownloadsBookmarksAdvancedStatus {
        contract: CPF4_DOWNLOADS_BOOKMARKS_ADVANCED_PARITY_STAMP.into(),
        download_shelf_depth_ready: chrome_download_shelf_depth_ready(),
        bookmark_bar_depth_ready: chrome_bookmark_bar_depth_ready(),
        cpf4_3_4_bundle_ready: crate::cpf4_download_shelf_contract_ready()
            && crate::cpf4_bookmark_dnd_contract_ready(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w21_downloads_bookmarks_fixture_parses() {
        let f = cpf4_downloads_bookmarks_depth_fixture().expect("fixture");
        assert_eq!(f.contract, CPF4_DOWNLOADS_BOOKMARKS_DEPTH_CONTRACT);
    }

    #[test]
    fn w21_shell_ready_gate() {
        assert!(
            crate::cpf4_multi_window_advanced::cpf4_shell_chrome_100_w20_ready(),
            "w20"
        );
        assert!(plan_w21_documented(), "plan");
        assert!(downloads_bookmarks_advanced_w21_js_ready(), "js");
        assert!(downloads_bookmarks_field_audit_script_ready(), "audit");
        assert!(chrome_download_shelf_depth_ready(), "download depth");
        assert!(chrome_bookmark_bar_depth_ready(), "bookmark depth");
        assert!(crate::cpf4_shell_chrome_100_w7_ready(), "w7");
        assert!(crate::cpf4_download_shelf_contract_ready(), "cpf4.4");
        assert!(crate::cpf4_bookmark_dnd_contract_ready(), "cpf4.3");
        assert!(cpf4_shell_chrome_100_w21_ready(), "w21 composite");
    }
}
