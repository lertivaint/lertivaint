#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if std::env::args().any(|a| a == "--export-operator-parity-json") {
        std::process::exit(explorer_desktop_lib::export_operator_parity_json_cli());
    }
    explorer_desktop_lib::run();
}
