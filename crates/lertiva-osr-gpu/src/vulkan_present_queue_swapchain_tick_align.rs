//! Present queue swapchain tick align spike atop vsync rearm latch.

pub fn vulkan_present_queue_swapchain_tick_align_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_swapchain_tick_align_plan() -> &'static str {
    "VkQueue swapchain tick align after present queue vsync rearm latch"
}

pub fn vulkan_present_queue_swapchain_tick_align_outcome(
    queue_vsync_rearm_latch_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_swapchain_tick_align_enabled() {
        return "disabled".into();
    }
    if queue_vsync_rearm_latch_outcome.contains("_v1") && e2e_wired {
        "present_queue_swapchain_tick_align_v1".into()
    } else if queue_vsync_rearm_latch_outcome.contains("present_queue_vsync_rearm_latch") {
        "present_queue_swapchain_tick_align_probe_v1".into()
    } else {
        "present_queue_swapchain_tick_align_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_swapchain_tick_align_follows_vsync_rearm() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN", "1");
        let out = vulkan_present_queue_swapchain_tick_align_outcome(
            "present_queue_vsync_rearm_latch_v1",
            true,
        );
        assert!(out.contains("present_queue_swapchain_tick_align"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN");
    }
}
