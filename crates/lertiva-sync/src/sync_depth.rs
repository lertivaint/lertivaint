//! C13 ölçek D %100 — Sync/PWA derinlik kapısı (gerçek sunucu / secret yok).

use crate::{
    cloud_sync_envelope_roundtrip, export_bookmark_tree, import_bookmark_tree,
    simulate_bidirectional_reading_list_sync, tabs_session_fixture, D100_SYNC_SURFACES,
};

/// Chrome/Firefox sync derinlik yüzeyi (stub).
pub fn c13_sync_depth_competitor_gate() -> bool {
    D100_SYNC_SURFACES.len() >= 5
        && export_bookmark_tree("d100-gate").is_ok()
        && import_bookmark_tree(
            &export_bookmark_tree("d100-gate").unwrap_or_default(),
            false,
        )
        .is_ok()
        && simulate_bidirectional_reading_list_sync()
            .map(|(a, b)| a >= 2 && b >= 3)
            .unwrap_or(false)
        && tabs_session_fixture().tab_count >= 1
        && cloud_sync_envelope_roundtrip("device-d100", "{\"ok\":true}").is_ok()
}
