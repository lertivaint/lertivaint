//! Shell-reported OSR viewport (DIP + DPR) → CEF shim / env.

use std::sync::Mutex;

static LAST: Mutex<Option<(u32, u32, f32)>> = Mutex::new(None);

pub fn remember_osr_view(width_dip: u32, height_dip: u32, device_scale: f32) {
    if width_dip == 0 || height_dip == 0 {
        return;
    }
    let scale = if device_scale >= 1.0 {
        device_scale.min(3.0)
    } else {
        default_device_scale()
    };
    if let Ok(mut g) = LAST.lock() {
        *g = Some((width_dip, height_dip, scale));
    }
    std::env::set_var("LERTIVAINT_OSR_VIEW_WIDTH", width_dip.to_string());
    std::env::set_var("LERTIVAINT_OSR_VIEW_HEIGHT", height_dip.to_string());
    std::env::set_var("LERTIVAINT_OSR_DEVICE_SCALE", format!("{scale:.3}"));
    let budget = lertiva_core::osr_shm::product_shm_byte_budget().max(16 * 1024 * 1024);
    std::env::set_var("LERTIVAINT_OSR_SHM_MAX_BYTES", budget.to_string());
}

fn default_device_scale() -> f32 {
    #[cfg(target_os = "macos")]
    {
        return 2.0;
    }
    #[cfg(not(target_os = "macos"))]
    {
        1.0
    }
}

pub fn last_osr_view() -> Option<(u32, u32, f32)> {
    LAST.lock().ok().and_then(|g| *g)
}

/// Apply last shell viewport to the CEF shim when embedded OSR is active.
pub fn apply_to_cef_shim_if_embedded() {
    let dims = LAST.lock().ok().and_then(|g| *g);
    let Some((w, h, scale)) = dims else {
        return;
    };
    #[cfg(feature = "cef-embed")]
    {
        let _ = lertiva_cef_shim::set_osr_view(w as i32, h as i32, scale);
    }
}
