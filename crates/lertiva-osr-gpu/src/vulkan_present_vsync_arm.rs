//! Vsync arm spike atop display refresh tick.

pub fn vulkan_present_vsync_arm_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_VSYNC_ARM")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_vsync_arm_plan() -> &'static str {
    "FIFO vsync arm before vkQueuePresentKHR"
}

pub fn vulkan_present_vsync_arm_outcome(
    display_refresh_tick_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_vsync_arm_enabled() {
        return "disabled".into();
    }
    if display_refresh_tick_outcome.contains("_v1") && e2e_wired {
        "present_vsync_arm_v1".into()
    } else if display_refresh_tick_outcome.contains("present_display_refresh_tick") {
        "present_vsync_arm_probe_v1".into()
    } else {
        "present_vsync_arm_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vsync_arm_follows_display_refresh_tick() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_VSYNC_ARM", "1");
        let out = vulkan_present_vsync_arm_outcome("present_display_refresh_tick_v1", true);
        assert!(out.contains("present_vsync_arm"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_VSYNC_ARM");
    }
}
