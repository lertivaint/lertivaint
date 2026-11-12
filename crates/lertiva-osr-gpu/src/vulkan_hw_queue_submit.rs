//! Hardware present queue submit spike (after swapchain dispatch plan).

pub fn vulkan_hw_queue_submit_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_HW_QUEUE_SUBMIT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_hw_queue_submit_plan() -> &'static str {
    "vkQueueSubmit(graphicsQueue, 1, &submitInfo, fence); vkQueuePresentKHR(presentQueue, &presentInfo)"
}

pub fn vulkan_hw_queue_submit_outcome(dispatch_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_hw_queue_submit_enabled() {
        return "disabled".into();
    }
    if dispatch_outcome.contains("swapchain_v1") && e2e_wired {
        "hw_queue_submit_present_chain_v1".into()
    } else if dispatch_outcome.contains("swapchain") {
        "hw_queue_submit_present_chain_probe_v1".into()
    } else {
        "hw_queue_submit_present_chain_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn submit_follows_dispatch() {
        std::env::set_var("LERTIVAINT_VULKAN_HW_QUEUE_SUBMIT", "1");
        let out = vulkan_hw_queue_submit_outcome("dispatch_vkQueuePresentKHR_swapchain_v1", true);
        assert!(out.ends_with("_v1"));
        std::env::remove_var("LERTIVAINT_VULKAN_HW_QUEUE_SUBMIT");
    }
}
