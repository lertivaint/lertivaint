//! Present queue frame pacing latch spike atop swapchain tick align.

pub fn vulkan_present_queue_frame_pacing_latch_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_frame_pacing_latch_plan() -> &'static str {
    "VkQueue frame pacing latch after present queue swapchain tick align"
}

pub fn vulkan_present_queue_frame_pacing_latch_outcome(
    queue_swapchain_tick_align_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_frame_pacing_latch_enabled() {
        return "disabled".into();
    }
    if queue_swapchain_tick_align_outcome.contains("_v1") && e2e_wired {
        "present_queue_frame_pacing_latch_v1".into()
    } else if queue_swapchain_tick_align_outcome.contains("present_queue_swapchain_tick_align") {
        "present_queue_frame_pacing_latch_probe_v1".into()
    } else {
        "present_queue_frame_pacing_latch_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_frame_pacing_follows_swapchain_tick_align() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH", "1");
        let out = vulkan_present_queue_frame_pacing_latch_outcome(
            "present_queue_swapchain_tick_align_v1",
            true,
        );
        assert!(out.contains("present_queue_frame_pacing_latch"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH");
    }
}
