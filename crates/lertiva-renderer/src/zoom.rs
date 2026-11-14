//! S4 — per-tab zoom forwarded to paint (mock scales logical size; CEF later).

use crate::engine::NavigateOutcome;
use std::sync::{LazyLock, Mutex};

pub const ZOOM_MIN: f32 = 0.5;
pub const ZOOM_MAX: f32 = 3.0;
pub const BASE_FRAME_WIDTH: u32 = 800;
pub const BASE_FRAME_HEIGHT: u32 = 600;

static TAB_ZOOM: LazyLock<Mutex<std::collections::HashMap<u32, f32>>> =
    LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));

pub fn clamp_zoom(factor: f32) -> f32 {
    factor.clamp(ZOOM_MIN, ZOOM_MAX)
}

pub fn tab_zoom_factor(tab_id: u32) -> f32 {
    TAB_ZOOM
        .lock()
        .ok()
        .and_then(|g| g.get(&tab_id).copied())
        .map(clamp_zoom)
        .unwrap_or(1.0)
}

pub fn set_tab_zoom_factor(tab_id: u32, factor: f32) -> f32 {
    let clamped = clamp_zoom(factor);
    if let Ok(mut guard) = TAB_ZOOM.lock() {
        guard.insert(tab_id, clamped);
    }
    clamped
}

/// Apply renderer-local zoom to navigation/paint outcome (logical viewport).
pub fn apply_tab_zoom(out: &mut NavigateOutcome, tab_id: u32) {
    let zoom = tab_zoom_factor(tab_id);
    if (zoom - 1.0).abs() < f32::EPSILON {
        return;
    }
    out.frame_width = scaled_dim(BASE_FRAME_WIDTH, zoom);
    out.frame_height = scaled_dim(BASE_FRAME_HEIGHT, zoom);
    out.osr.byte_len = u64::from(out.frame_width) * u64::from(out.frame_height) * 4;
    if !out.paint_backend.contains(":zoom=") {
        out.paint_backend = format!("{}:zoom={zoom:.2}", out.paint_backend);
    }
}

fn scaled_dim(base: u32, zoom: f32) -> u32 {
    ((base as f32 * zoom).round() as u32).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s4_zoom_scales_logical_frame() {
        set_tab_zoom_factor(9, 1.5);
        assert_eq!(scaled_dim(BASE_FRAME_WIDTH, tab_zoom_factor(9)), 1200);
        assert_eq!(scaled_dim(BASE_FRAME_HEIGHT, tab_zoom_factor(9)), 900);
    }
}
