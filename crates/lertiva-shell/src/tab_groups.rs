//! S5 — sekme grupları (Chrome benzeri; stub yok).

use serde::{Deserialize, Serialize};

pub const GROUP_COLORS: &[&str] = &["blue", "pink", "green", "orange", "purple"];

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TabGroup {
    pub id: u32,
    pub label: String,
    pub color: String,
    pub collapsed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct TabGroupView {
    pub id: u32,
    pub label: String,
    pub color: String,
    pub collapsed: bool,
    pub tab_ids: Vec<u32>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct TabGroupsStatus {
    pub groups: Vec<TabGroupView>,
}

pub fn color_for_group_id(id: u32) -> String {
    GROUP_COLORS[(id as usize) % GROUP_COLORS.len()].to_string()
}

pub(crate) fn sanitize_group_label(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}
