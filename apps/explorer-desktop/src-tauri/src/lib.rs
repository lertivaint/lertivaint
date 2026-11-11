use lertiva_shell::ShellState;
use std::sync::Mutex;
use tauri::State;

struct AppState(Mutex<ShellState>);

#[tauri::command]
fn navigate(state: State<AppState>, url: String) -> Result<String, String> {
    let mut shell = state.0.lock().map_err(|e| e.to_string())?;
    shell.navigate_active(&url).map_err(|e| e.to_string())?;
    Ok(shell
        .active_tab()
        .map(|t| t.display_location())
        .ok_or_else(|| "no active tab".to_string())?)
}

#[tauri::command]
fn new_tab(state: State<AppState>, url: String) -> Result<String, String> {
    let mut shell = state.0.lock().map_err(|e| e.to_string())?;
    shell.new_tab(&url).map_err(|e| e.to_string())?;
    Ok(shell
        .active_tab()
        .map(|t| t.display_location())
        .ok_or_else(|| "no active tab".to_string())?)
}

#[tauri::command]
fn tab_titles(state: State<AppState>) -> Result<Vec<String>, String> {
    let shell = state.0.lock().map_err(|e| e.to_string())?;
    Ok(shell.tabs.iter().map(|t| t.title.clone()).collect())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState(Mutex::new(ShellState::with_integrations(
            lertiva_integration_bootstrap::default_hub(),
        ))))
        .invoke_handler(tauri::generate_handler![navigate, new_tab, tab_titles])
        .run(tauri::generate_context!())
        .expect("explorer desktop failed to start");
}
