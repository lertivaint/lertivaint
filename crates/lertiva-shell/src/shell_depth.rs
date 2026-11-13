//! C2 ölçek D %100 — kabuk chrome derinlik kapısı.

use crate::{ShellState, D100_SHELL_SURFACES};

/// Chrome/Firefox kabuk derinliği (stub yüzeyler).
pub fn c2_shell_depth_competitor_gate() -> bool {
    let mut shell = ShellState::new();
    D100_SHELL_SURFACES.len() >= 6
        && {
            let bar = shell.bookmark_bar_stub_status();
            bar.bar_visible && bar.items.len() >= 3
        }
        && shell.set_active_zoom(1.25).is_ok()
        && (shell.active_zoom_factor() - 1.25).abs() < f32::EPSILON
        && shell.find_in_page_stub("example") >= 1
        && !shell.active_tab_group_stub().is_empty()
        && {
            shell.push_download_stub("sample.bin");
            shell.download_shelf_stub().len() >= 1
        }
        && shell.session_restore_snapshot().tab_count >= 1
        && shell
            .navigate_active("https://example.org/")
            .is_ok()
            && shell.go_back_active().is_ok()
}
