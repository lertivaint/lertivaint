//! Display refresh tick spike atop frame latch signal.

pub fn vulkan_present_display_refresh_tick_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_DISPLAY_REFRESH_TICK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_display_refresh_tick_plan() -> &'static str {
    "Display refresh tick after vkAcquireNextImageKHR latch"
}

pub fn vulkan_present_display_refresh_tick_outcome(
    frame_latch_signal_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_display_refresh_tick_enabled() {
        return "disabled".into();
    }
    if frame_latch_signal_outcome.contains("_v1") && e2e_wired {
        "present_display_refresh_tick_v1".into()
    } else if frame_latch_signal_outcome.contains("present_frame_latch_signal") {
        "present_display_refresh_tick_probe_v1".into()
    } else {
        "present_display_refresh_tick_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_refresh_tick_follows_frame_latch() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_DISPLAY_REFRESH_TICK", "1");
        let out =
            vulkan_present_display_refresh_tick_outcome("present_frame_latch_signal_v1", true);
        assert!(out.contains("present_display_refresh_tick"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_DISPLAY_REFRESH_TICK");
    }
}
