//! CPF-4.3 — yer imi çubuğu klasör + sürükle-bırak.

pub const CPF4_BOOKMARK_FOLDER_DND_CONTRACT: &str = "cpf4-3-bookmark-dnd-v1";

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4BookmarkDndFixture {
    pub contract: String,
    pub bar_reorder: bool,
    pub drop_into_folder: bool,
    pub shell_bookmark_dnd_ipc: bool,
}

pub fn cpf4_bookmark_dnd_fixture() -> Option<Cpf4BookmarkDndFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4-bookmark-folder-dnd-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn bookmark_dnd_ui_documented() -> bool {
    const CHROME: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    CHROME.contains("initBookmarkBarDnD")
        && CHROME.contains("bookmark-drop-target")
        && CHROME.contains("__lertivaShellMoveBookmarkToFolder")
}

fn bookmark_dnd_ipc_documented() -> bool {
    const LIB: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/src-tauri/src/lib.rs"
    ));
    LIB.contains("shell_reorder_bookmark_bar")
        && LIB.contains("shell_move_bookmark_to_folder")
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4BookmarkDndStatus {
    pub contract: String,
    pub bar_reorder_ready: bool,
    pub drop_into_folder_ready: bool,
    pub shell_bookmark_dnd_ipc_ready: bool,
}

pub fn cpf4_bookmark_dnd_status() -> Cpf4BookmarkDndStatus {
    let fixture = cpf4_bookmark_dnd_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF4_BOOKMARK_FOLDER_DND_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf4BookmarkDndFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf4BookmarkDndStatus {
        contract,
        bar_reorder_ready: ready(|f| f.bar_reorder),
        drop_into_folder_ready: ready(|f| f.drop_into_folder) && bookmark_dnd_ui_documented(),
        shell_bookmark_dnd_ipc_ready: ready(|f| f.shell_bookmark_dnd_ipc)
            && bookmark_dnd_ipc_documented(),
    }
}

pub fn cpf4_bookmark_dnd_contract_ready() -> bool {
    let st = cpf4_bookmark_dnd_status();
    cpf4_bookmark_dnd_fixture()
        .is_some_and(|f| f.contract == CPF4_BOOKMARK_FOLDER_DND_CONTRACT)
        && st.bar_reorder_ready
        && st.drop_into_folder_ready
        && st.shell_bookmark_dnd_ipc_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf4_bookmark_dnd_gate() {
        assert!(cpf4_bookmark_dnd_contract_ready());
    }
}