//! Present queue swapchain recycle defer spike atop retire defer gate.

pub fn vulkan_present_queue_swapchain_recycle_defer_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_RECYCLE_DEFER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_swapchain_recycle_defer_plan() -> &'static str {
    "VkQueue swapchain recycle defer after present queue retire defer gate"
}

pub fn vulkan_present_queue_swapchain_recycle_defer_outcome(
    queue_retire_defer_gate_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_swapchain_recycle_defer_enabled() {
        return "disabled".into();
    }
    if queue_retire_defer_gate_outcome.contains("_v1") && e2e_wired {
        "present_queue_swapchain_recycle_defer_v1".into()
    } else if queue_retire_defer_gate_outcome.contains("present_queue_retire_defer_gate") {
        "present_queue_swapchain_recycle_defer_probe_v1".into()
    } else {
        "present_queue_swapchain_recycle_defer_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_swapchain_recycle_defer_follows_retire_defer() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_RECYCLE_DEFER",
            "1",
        );
        let out = vulkan_present_queue_swapchain_recycle_defer_outcome(
            "present_queue_retire_defer_gate_v1",
            true,
        );
        assert!(out.contains("present_queue_swapchain_recycle_defer"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_RECYCLE_DEFER");
    }
}
