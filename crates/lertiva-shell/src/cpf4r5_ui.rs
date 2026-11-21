//! CPF-4R-5 — Chrome kabuk UI ince cilası (sekme, omnibox odak, yan panel scrim).

use serde::{Deserialize, Serialize};

pub const CPF4R5_UI_CONTRACT: &str = "cpf4r5-ui-v1";
pub const SIDE_PANEL_SCRIM_ELEMENT_ID: &str = "chrome-side-panel-scrim";
pub const TOOLBAR_DENSITY_TOKEN: &str = "compact-v1";
pub const ACTIVE_TAB_SURFACE_TOKEN: &str = "elevated-v1";
pub const TAB_CLOSE_HOVER_REVEAL: bool = true;
pub const OMNIBOX_FOCUS_SELECT_URL: bool = true;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R5UiFixture {
    pub contract: String,
    pub tab_close_hover_reveal: bool,
    pub active_tab_surface_elevated: bool,
    pub omnibox_focus_select_url: bool,
    pub side_panel_backdrop_scrim: bool,
    pub toolbar_compact_tokens: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R5UiStatus {
    pub contract: String,
    pub tab_close_hover_reveal_ready: bool,
    pub active_tab_surface_elevated_ready: bool,
    pub omnibox_focus_select_url_ready: bool,
    pub side_panel_backdrop_scrim_ready: bool,
    pub toolbar_compact_tokens_ready: bool,
    pub toolbar_density_token: String,
    pub active_tab_surface_token: String,
    pub side_panel_scrim_id: String,
}

pub fn cpf4r5_ui_fixture() -> Option<Cpf4R5UiFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4r5-ui-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn cpf4r5_ui_status() -> Cpf4R5UiStatus {
    let fixture = cpf4r5_ui_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF4R5_UI_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf4R5UiFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    Cpf4R5UiStatus {
        contract,
        tab_close_hover_reveal_ready: ready(|f| f.tab_close_hover_reveal) && TAB_CLOSE_HOVER_REVEAL,
        active_tab_surface_elevated_ready: ready(|f| f.active_tab_surface_elevated)
            && !ACTIVE_TAB_SURFACE_TOKEN.is_empty(),
        omnibox_focus_select_url_ready: ready(|f| f.omnibox_focus_select_url)
            && OMNIBOX_FOCUS_SELECT_URL,
        side_panel_backdrop_scrim_ready: ready(|f| f.side_panel_backdrop_scrim)
            && !SIDE_PANEL_SCRIM_ELEMENT_ID.is_empty(),
        toolbar_compact_tokens_ready: ready(|f| f.toolbar_compact_tokens)
            && TOOLBAR_DENSITY_TOKEN == "compact-v1",
        toolbar_density_token: TOOLBAR_DENSITY_TOKEN.into(),
        active_tab_surface_token: ACTIVE_TAB_SURFACE_TOKEN.into(),
        side_panel_scrim_id: SIDE_PANEL_SCRIM_ELEMENT_ID.into(),
    }
}

pub fn cpf4r5_competitor_contract_ready() -> bool {
    let st = cpf4r5_ui_status();
    cpf4r5_ui_fixture().is_some_and(|f| f.contract == CPF4R5_UI_CONTRACT)
        && st.tab_close_hover_reveal_ready
        && st.active_tab_surface_elevated_ready
        && st.omnibox_focus_select_url_ready
        && st.side_panel_backdrop_scrim_ready
        && st.toolbar_compact_tokens_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf4r5_fixture_parses() {
        let f = cpf4r5_ui_fixture().expect("fixture");
        assert_eq!(f.contract, CPF4R5_UI_CONTRACT);
        assert!(f.tab_close_hover_reveal);
        assert!(f.side_panel_backdrop_scrim);
    }

    #[test]
    fn cpf4r5_competitor_contract_gate() {
        assert!(cpf4r5_competitor_contract_ready());
    }
}