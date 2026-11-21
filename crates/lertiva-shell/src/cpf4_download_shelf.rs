//! CPF-4.4 — indirme rafı: ilerleme, aç, iptal.

pub const CPF4_DOWNLOAD_SHELF_CONTRACT: &str = "cpf4-4-download-shelf-v1";

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4DownloadShelfFixture {
    pub contract: String,
    pub progress_bar: bool,
    pub open_complete: bool,
    pub cancel_in_flight: bool,
    pub shell_download_ipc: bool,
}

pub fn cpf4_download_shelf_fixture() -> Option<Cpf4DownloadShelfFixture> {
    const EMBED: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/shell/cpf4-download-shelf-fixture.json"
    ));
    serde_json::from_str(EMBED).ok()
}

fn download_shelf_ui_documented() -> bool {
    const CHROME: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-chrome.js"
    ));
    CHROME.contains("download-progress-percent")
        && CHROME.contains("__lertivaShellCancelDownload")
        && CHROME.contains("__lertivaShellOpenDownload")
}

fn download_shelf_ipc_documented() -> bool {
    const LIB: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/src-tauri/src/lib.rs"
    ));
    LIB.contains("shell_cancel_download")
        && LIB.contains("shell_download_shelf_parity_status")
        && LIB.contains("shell_open_download")
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf4DownloadShelfStatus {
    pub contract: String,
    pub progress_bar_ready: bool,
    pub open_complete_ready: bool,
    pub cancel_in_flight_ready: bool,
    pub shell_download_ipc_ready: bool,
}

pub fn cpf4_download_shelf_status() -> Cpf4DownloadShelfStatus {
    let fixture = cpf4_download_shelf_fixture();
    let contract = fixture
        .as_ref()
        .map(|f| f.contract.clone())
        .unwrap_or_else(|| CPF4_DOWNLOAD_SHELF_CONTRACT.to_string());
    let ready = |flag: fn(&Cpf4DownloadShelfFixture) -> bool| fixture.as_ref().is_some_and(flag);
    Cpf4DownloadShelfStatus {
        contract,
        progress_bar_ready: ready(|f| f.progress_bar) && download_shelf_ui_documented(),
        open_complete_ready: ready(|f| f.open_complete),
        cancel_in_flight_ready: ready(|f| f.cancel_in_flight) && download_shelf_ui_documented(),
        shell_download_ipc_ready: ready(|f| f.shell_download_ipc) && download_shelf_ipc_documented(),
    }
}

pub fn cpf4_download_shelf_contract_ready() -> bool {
    let st = cpf4_download_shelf_status();
    cpf4_download_shelf_fixture()
        .is_some_and(|f| f.contract == CPF4_DOWNLOAD_SHELF_CONTRACT)
        && st.progress_bar_ready
        && st.open_complete_ready
        && st.cancel_in_flight_ready
        && st.shell_download_ipc_ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpf4_download_shelf_gate() {
        assert!(cpf4_download_shelf_contract_ready());
    }

    #[test]
    fn s6_download_cancel_queued() {
        let mut shell = crate::ShellState::default();
        let item = shell.queue_download("https://example.com/a", "a.bin", 1);
        shell.cancel_download(item.id).expect("cancel");
        assert_eq!(item.id, shell.downloads[0].id);
        assert_eq!(
            shell.downloads[0].state,
            crate::DownloadState::Cancelled
        );
    }
}