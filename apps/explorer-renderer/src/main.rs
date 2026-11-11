fn main() {
    if let Err(e) = lertiva_renderer::run_main() {
        eprintln!("explorer-renderer: {e}");
        std::process::exit(1);
    }
}
