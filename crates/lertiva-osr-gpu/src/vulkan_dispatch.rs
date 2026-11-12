//! Swapchain dispatch spike for `vkQueuePresentKHR` (no real GPU present call).

pub fn vulkan_dispatch_present_khr_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_DISPATCH_PRESENT_KHR")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_dispatch_present_khr_plan() -> &'static str {
    "vkQueuePresentKHR(presentQueue, &VkPresentInfoKHR { swapchain, pImageIndices, waitSemaphoreCount })"
}

/// Simulated dispatch outcome from dlsym probe + e2e wiring.
pub fn vulkan_dispatch_present_khr_outcome(dlsym_probe: &str, e2e_wired: bool) -> String {
    if !vulkan_dispatch_present_khr_enabled() {
        return "disabled".into();
    }
    if dlsym_probe.contains("resolved") && e2e_wired {
        "dispatch_vkQueuePresentKHR_swapchain_v1".into()
    } else if dlsym_probe.contains("resolved") {
        "dispatch_vkQueuePresentKHR_swapchain_probe_only_v1".into()
    } else {
        "dispatch_vkQueuePresentKHR_swapchain_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outcome_respects_probe() {
        std::env::set_var("LERTIVAINT_VULKAN_DISPATCH_PRESENT_KHR", "1");
        assert!(
            vulkan_dispatch_present_khr_outcome("dlsym_vkQueuePresentKHR_resolved_v1", true)
                .contains("_v1")
        );
        std::env::remove_var("LERTIVAINT_VULKAN_DISPATCH_PRESENT_KHR");
    }
}
