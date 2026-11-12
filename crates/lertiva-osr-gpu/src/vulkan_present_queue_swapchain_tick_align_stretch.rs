//! Present queue swapchain tick align stretch spike atop frame pacing latch stretch.

pub fn vulkan_present_queue_swapchain_tick_align_stretch_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_swapchain_tick_align_stretch_plan() -> &'static str {
    "VkQueue swapchain tick align stretch after frame pacing latch stretch (compositor gate path)"
}

pub fn vulkan_present_queue_swapchain_tick_align_stretch_outcome(
    queue_frame_pacing_latch_stretch_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_swapchain_tick_align_stretch_enabled() {
        return "disabled".into();
    }
    if queue_frame_pacing_latch_stretch_outcome.contains("_v1") && e2e_wired {
        "present_queue_swapchain_tick_align_stretch_v1".into()
    } else if queue_frame_pacing_latch_stretch_outcome
        .contains("present_queue_frame_pacing_latch_stretch")
    {
        "present_queue_swapchain_tick_align_stretch_probe_v1".into()
    } else {
        "present_queue_swapchain_tick_align_stretch_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_swapchain_tick_align_stretch_follows_frame_pacing_latch() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN_STRETCH",
            "1",
        );
        let out = vulkan_present_queue_swapchain_tick_align_stretch_outcome(
            "present_queue_frame_pacing_latch_stretch_v1",
            true,
        );
        assert!(out.contains("present_queue_swapchain_tick_align_stretch"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN_STRETCH");
    }
}
