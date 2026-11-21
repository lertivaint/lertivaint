//! CPF-4 Chrome %100 W15 — sekme gelişmiş parity (arama, ses, pencereye sürükle, hover önizleme).

use crate::{ShellError, ShellState, Tab};
use serde::{Deserialize, Serialize};

pub const CPF4_SHELL_CHROME_100_W15_CONTRACT: &str = "cpf4-shell-chrome-100-w15-v1";
pub const CPF4_TAB_ADVANCED_PARITY_STAMP: &str = "chrome-tab-advanced-v1";

const AUDIO_LOCATION_HINTS: &[&str] = &[
    "youtube.com",
    "youtu.be",
    "spotify.com",
    "soundcloud.com",
    "music.youtube.com",
    "vimeo.com",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TabWindowTransfer {
    pub title: String,
    pub location: String,
    pub pinned: bool,
    pub group_id: Option<u32>,
    pub zoom_factor: f32,
}

pub fn location_suggests_tab_audio(location: &str) -> bool {
    let lower = location.to_lowercase();
    AUDIO_LOCATION_HINTS.iter().any(|hint| lower.contains(hint))
}

pub fn tab_audible(tab: &Tab) -> bool {
    location_suggests_tab_audio(&tab.display_location()) && !tab.audio_muted
}

impl ShellState {
    pub fn detach_tab_for_new_window(
        &mut self,
        tab_id: u32,
    ) -> Result<TabWindowTransfer, ShellError> {
        if self.tabs.len() <= 1 {
            return Err(ShellError::LastTab);
        }
        let pos = self
            .tabs
            .iter()
            .position(|t| t.id == tab_id)
            .ok_or(ShellError::TabNotFound)?;
        let tab = self.tabs.remove(pos);
        let location = tab.display_location();
        let transfer = TabWindowTransfer {
            title: tab.title,
            location,
            pinned: tab.pinned,
            group_id: tab.group_id,
            zoom_factor: tab.zoom_factor,
        };
        if self.active_tab_id == tab_id {
            self.active_tab_id = self
                .tabs
                .last()
                .map(|t| t.id)
                .ok_or(ShellError::NoActiveTab)?;
        }
        Ok(transfer)
    }

    pub fn adopt_tab_from_transfer(
        &mut self,
        transfer: TabWindowTransfer,
    ) -> Result<u32, ShellError> {
        let id = self.new_tab(&transfer.location)?;
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(ShellError::TabNotFound)?;
        tab.title = transfer.title;
        tab.pinned = transfer.pinned;
        tab.group_id = transfer.group_id;
        tab.zoom_factor = transfer.zoom_factor.clamp(0.5, 3.0);
        self.activate_tab(id)?;
        Ok(id)
    }

    pub fn toggle_tab_audio_mute(&mut self, tab_id: u32) -> Result<bool, ShellError> {
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == tab_id)
            .ok_or(ShellError::TabNotFound)?;
        tab.audio_muted = !tab.audio_muted;
        Ok(tab.audio_muted)
    }
}

fn plan_w15_documented() -> bool {
    const DOC: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/CPF4_SHELL_CHROME_100.md"
    ));
    DOC.contains("verify-cpf4-shell-chrome-100-wave15.mjs") && DOC.contains("W15")
}

fn tab_advanced_w15_css_ready() -> bool {
    const CSS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/product-premium.css"
    ));
    CSS.contains(".chrome-tab-search")
        && CSS.contains(".tab-audio-indicator")
        && CSS.contains(".chrome-tab-drag-new-window")
        && CSS.contains(".chrome-tab-hover-preview")
}

fn tab_advanced_w15_js_ready() -> bool {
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
    JS.contains("syncChromeShellChrome100W15Markers")
        && JS.contains("cpf4ShellChromeTabAdvancedParityPercent")
        && JS.contains("initChromeTabSearch")
        && JS.contains("initChromeTabHoverPreview")
        && JS.contains("initChromeTabDragNewWindow")
        && JS.contains(CPF4_SHELL_CHROME_100_W15_CONTRACT)
        && JS.contains("data-cpf4-shell-chrome-tab-advanced-parity-percent")
        && MAIN.contains("shell_detach_tab_to_new_window")
        && MAIN.contains("openChromeTabSearch")
        && HTML.contains("chrome-tab-search")
        && HTML.contains("chrome-tab-drag-new-window")
        && HTML.contains("chrome-tab-hover-preview")
}

pub fn cpf4_shell_chrome_100_w15_ready() -> bool {
    let _ = (
        CPF4_SHELL_CHROME_100_W15_CONTRACT,
        CPF4_TAB_ADVANCED_PARITY_STAMP,
    );
    crate::cpf4_shell_chrome_100_w14_ready()
        && plan_w15_documented()
        && tab_advanced_w15_css_ready()
        && tab_advanced_w15_js_ready()
        && crate::cpf4r2_competitor_contract_ready()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_location_hint_youtube() {
        assert!(location_suggests_tab_audio(
            "https://www.youtube.com/watch?v=1"
        ));
        assert!(!location_suggests_tab_audio("https://example.com/"));
    }

    #[test]
    fn detach_and_adopt_round_trip() {
        let mut primary = ShellState::new();
        let second = primary.new_tab("https://example.org/").expect("tab");
        let transfer = primary.detach_tab_for_new_window(second).expect("detach");
        assert_eq!(transfer.location, "https://example.org/");
        let mut secondary = ShellState::new();
        let adopted = secondary.adopt_tab_from_transfer(transfer).expect("adopt");
        assert_eq!(secondary.tabs.len(), 2);
        assert!(secondary.tabs.iter().any(|t| t.id == adopted));
    }
}
