//! Fence/semaphore sync spike before present (after HW queue submit plan).

pub fn vulkan_present_sync_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_SYNC")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_sync_plan() -> &'static str {
    "vkWaitForFences + vkAcquireNextImageKHR + vkQueueSubmit + vkQueuePresentKHR"
}

pub fn vulkan_present_sync_outcome(hw_submit_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_sync_enabled() {
        return "disabled".into();
    }
    if hw_submit_outcome.contains("chain_v1") && e2e_wired {
        "present_sync_fence_semaphore_v1".into()
    } else if hw_submit_outcome.contains("chain") {
        "present_sync_fence_semaphore_probe_v1".into()
    } else {
        "present_sync_fence_semaphore_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_follows_hw_submit() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_SYNC", "1");
        let out = vulkan_present_sync_outcome("hw_queue_submit_present_chain_v1", true);
        assert!(out.contains("v1"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_SYNC");
    }
}
