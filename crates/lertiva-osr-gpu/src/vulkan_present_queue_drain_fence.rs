//! Present queue drain fence spike atop swapchain retire handshake.

pub fn vulkan_present_queue_drain_fence_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_FENCE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_drain_fence_plan() -> &'static str {
    "VkQueue present drain fence before queue idle"
}

pub fn vulkan_present_queue_drain_fence_outcome(
    swapchain_retire_handshake_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_drain_fence_enabled() {
        return "disabled".into();
    }
    if swapchain_retire_handshake_outcome.contains("_v1") && e2e_wired {
        "present_queue_drain_fence_v1".into()
    } else if swapchain_retire_handshake_outcome.contains("present_swapchain_retire_handshake") {
        "present_queue_drain_fence_probe_v1".into()
    } else {
        "present_queue_drain_fence_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_drain_follows_swapchain_retire() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_FENCE", "1");
        let out =
            vulkan_present_queue_drain_fence_outcome("present_swapchain_retire_handshake_v1", true);
        assert!(out.contains("present_queue_drain_fence"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_FENCE");
    }
}
