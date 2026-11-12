//! Swapchain retire handshake spike atop vsync arm.

pub fn vulkan_present_swapchain_retire_handshake_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_SWAPCHAIN_RETIRE_HANDSHAKE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_swapchain_retire_handshake_plan() -> &'static str {
    "VkSwapchainKHR retire handshake before present queue drain"
}

pub fn vulkan_present_swapchain_retire_handshake_outcome(
    vsync_arm_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_swapchain_retire_handshake_enabled() {
        return "disabled".into();
    }
    if vsync_arm_outcome.contains("_v1") && e2e_wired {
        "present_swapchain_retire_handshake_v1".into()
    } else if vsync_arm_outcome.contains("present_vsync_arm") {
        "present_swapchain_retire_handshake_probe_v1".into()
    } else {
        "present_swapchain_retire_handshake_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swapchain_retire_follows_vsync_arm() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_SWAPCHAIN_RETIRE_HANDSHAKE", "1");
        let out = vulkan_present_swapchain_retire_handshake_outcome("present_vsync_arm_v1", true);
        assert!(out.contains("present_swapchain_retire_handshake"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_SWAPCHAIN_RETIRE_HANDSHAKE");
    }
}
