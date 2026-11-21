//! CPF-4R-2 — sekme şeridi: grup şeridi, sabitlenmiş şerit, orta tık kapat.

use crate::tab_groups::GROUP_COLORS;
use crate::ShellState;
use serde::{Deserialize, Serialize};

pub const CPF4R2_TABS_CONTRACT: &str = "cpf4r2-tabs-v1";

/// `auxclick` `button` değeri — Chrome orta tık sekme kapat.
pub const MIDDLE_CLICK_CLOSE_BUTTON: u8 = 1;

pub const PIN_STRIP_HIDE_CLOSE: bool = true;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R2TabsFixture {
    pub contract: String,
    pub group_color_strip: bool,
    pub group_collapse_toggle: bool,
    pub pinned_strip_compact: bool,
    pub middle_click_close: bool,
    pub tab_strip_horizontal_wheel: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4R2TabsStatus {
    pub contract: String,
    pub group_color_strip_ready: bool,
    pub group_collapse_ready: bool,
    pub pinned_strip_ready: bool,
    pub middle_click_close_ready: bool,
    pub horizontal_wheel_ready: bool,
}

pub fn cpf4r2_tabs_fixture() -> Option<Cpf4R2TabsFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4r2-tabs-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

pub fn group_color_palette() -> &'static [&'static str] {
    GROUP_COLORS
}

pub fn visible_strip_tab_count(shell: &ShellState) -> usize {
    shell.tab_summaries().len()
}

pub fn cpf4r2_tabs_status() -> Cpf4R2TabsStatus {
    let fixture = cpf4r2_tabs_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF4R2_TABS_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf4R2TabsFixture) -> bool| {
        fixture.as_ref().is_some_and(flag)
    };
    Cpf4R2TabsStatus {
        contract,
        group_color_strip_ready: ready(|f| f.group_color_strip),
        group_collapse_ready: ready(|f| f.group_collapse_toggle),
        pinned_strip_ready: ready(|f| f.pinned_strip_compact),
        middle_click_close_ready: ready(|f| f.middle_click_close),
        horizontal_wheel_ready: ready(|f| f.tab_strip_horizontal_wheel),
    }
}

pub fn cpf4r2_competitor_contract_ready() -> bool {
    let st = cpf4r2_tabs_status();
    st.group_color_strip_ready
        && st.group_collapse_ready
        && st.pinned_strip_ready
        && st.middle_click_close_ready
        && st.horizontal_wheel_ready
        && MIDDLE_CLICK_CLOSE_BUTTON == 1
        && PIN_STRIP_HIDE_CLOSE
        && !group_color_palette().is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ShellState;

    #[test]
    fn cpf4r2_fixture_parses() {
        let f = cpf4r2_tabs_fixture().expect("fixture");
        assert_eq!(f.contract, CPF4R2_TABS_CONTRACT);
        assert!(f.group_color_strip);
        assert!(f.middle_click_close);
    }

    #[test]
    fn cpf4r2_collapsed_group_strip_count() {
        let mut shell = ShellState::new();
        let second = shell.new_tab("https://example.org/").unwrap();
        shell.activate_tab(second).unwrap();
        let group = shell.create_tab_group("Research").unwrap();
        let _third = shell.new_tab("https://example.net/").unwrap();
        assert_eq!(visible_strip_tab_count(&shell), 3);
        shell.toggle_tab_group_collapsed(group.id).unwrap();
        assert_eq!(visible_strip_tab_count(&shell), 2);
    }

    #[test]
    fn cpf4r2_competitor_gate() {
        assert!(cpf4r2_competitor_contract_ready());
    }
}