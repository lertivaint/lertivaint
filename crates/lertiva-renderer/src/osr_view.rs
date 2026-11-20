//! Shell-reported OSR viewport (DIP + DPR) → CEF shim / env.

use std::sync::Mutex;

static LAST: Mutex<Option<(u32, u32, f32)>> = Mutex::new(None);
static LAST_CEF_APPLY: Mutex<Option<(u32, u32, f32)>> = Mutex::new(None);

fn normalize_osr_view(
    width_dip: u32,
    height_dip: u32,
    device_scale: f32,
) -> Option<(u32, u32, f32)> {
    if width_dip == 0 || height_dip == 0 {
        return None;
    }
    let scale = if device_scale >= 1.0 {
        device_scale.min(3.0)
    } else {
        default_device_scale()
    };
    Some((width_dip, height_dip, scale))
}

pub fn remember_osr_view(width_dip: u32, height_dip: u32, device_scale: f32) {
    let Some(dims) = normalize_osr_view(width_dip, height_dip, device_scale) else {
        return;
    };
    let unchanged = LAST
        .lock()
        .ok()
        .and_then(|g| *g)
        .is_some_and(|prev| prev == dims);
    if unchanged {
        return;
    }
    if let Ok(mut g) = LAST.lock() {
        *g = Some(dims);
    }
    std::env::set_var("LERTIVAINT_OSR_VIEW_WIDTH", dims.0.to_string());
    std::env::set_var("LERTIVAINT_OSR_VIEW_HEIGHT", dims.1.to_string());
    std::env::set_var("LERTIVAINT_OSR_DEVICE_SCALE", format!("{:.3}", dims.2));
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
    let already = LAST_CEF_APPLY
        .lock()
        .ok()
        .and_then(|g| *g)
        .is_some_and(|prev| prev == (w, h, scale));
    if already {
        return;
    }
    #[cfg(feature = "cef-embed")]
    {
        if lertiva_cef_shim::set_osr_view(w as i32, h as i32, scale).is_ok() {
            if let Ok(mut g) = LAST_CEF_APPLY.lock() {
                *g = Some((w, h, scale));
            }
        }
    }
    #[cfg(not(feature = "cef-embed"))]
    if let Ok(mut g) = LAST_CEF_APPLY.lock() {
        *g = Some((w, h, scale));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remember_osr_view_coalesces_identical() {
        remember_osr_view(1200, 627, 2.0);
        let first = last_osr_view();
        remember_osr_view(1200, 627, 2.0);
        assert_eq!(last_osr_view(), first);
    }
}
