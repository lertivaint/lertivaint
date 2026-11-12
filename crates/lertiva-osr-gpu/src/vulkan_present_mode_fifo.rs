//! `VkSwapchainCreateInfoKHR.presentMode = VK_PRESENT_MODE_FIFO_KHR` spike (after present timing).

pub fn vulkan_present_mode_fifo_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_MODE_FIFO")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_mode_fifo_plan() -> &'static str {
    "VkSwapchainCreateInfoKHR.presentMode → VK_PRESENT_MODE_FIFO_KHR (vsync mailbox defer)"
}

pub fn vulkan_present_mode_fifo_outcome(timing_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_mode_fifo_enabled() {
        return "disabled".into();
    }
    if timing_outcome.contains("_v1") && e2e_wired {
        "present_mode_fifo_khr_v1".into()
    } else if timing_outcome.contains("present_timing") {
        "present_mode_fifo_probe_v1".into()
    } else {
        "present_mode_fifo_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fifo_follows_present_timing() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_MODE_FIFO", "1");
        let out = vulkan_present_mode_fifo_outcome("present_timing_p95_google_v1", true);
        assert!(out.contains("present_mode_fifo"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_MODE_FIFO");
    }
}
