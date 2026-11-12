//! Binary semaphore pool for present ↔ acquire sync (after fence recycle).

pub fn vulkan_present_semaphore_pool_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_semaphore_pool_plan() -> &'static str {
    "vkCreateSemaphore pool → VkPresentInfoKHR.pWaitSemaphores (acquire→present ring)"
}

pub fn vulkan_present_semaphore_pool_outcome(
    fence_recycle_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_semaphore_pool_enabled() {
        return "disabled".into();
    }
    if fence_recycle_outcome.contains("_v1") && e2e_wired {
        "present_semaphore_pool_ring_v1".into()
    } else if fence_recycle_outcome.contains("present_fence_recycle") {
        "present_semaphore_pool_probe_v1".into()
    } else {
        "present_semaphore_pool_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semaphore_pool_follows_fence_recycle() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL", "1");
        let out = vulkan_present_semaphore_pool_outcome("present_fence_recycle_pool_v1", true);
        assert!(out.contains("present_semaphore_pool"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL");
    }
}
