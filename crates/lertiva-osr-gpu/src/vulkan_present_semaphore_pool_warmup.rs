//! vkSemaphore pool warmup spike atop fence recycle batch.

pub fn vulkan_present_semaphore_pool_warmup_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL_WARMUP")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_semaphore_pool_warmup_plan() -> &'static str {
    "vkSemaphore binary pool warmup before vkQueuePresentKHR"
}

pub fn vulkan_present_semaphore_pool_warmup_outcome(
    fence_recycle_batch_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_semaphore_pool_warmup_enabled() {
        return "disabled".into();
    }
    if fence_recycle_batch_outcome.contains("_v1") && e2e_wired {
        "present_semaphore_pool_warmup_v1".into()
    } else if fence_recycle_batch_outcome.contains("present_fence_recycle_batch") {
        "present_semaphore_pool_warmup_probe_v1".into()
    } else {
        "present_semaphore_pool_warmup_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semaphore_warmup_follows_fence_batch() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL_WARMUP", "1");
        let out =
            vulkan_present_semaphore_pool_warmup_outcome("present_fence_recycle_batch_v1", true);
        assert!(out.contains("present_semaphore_pool_warmup"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL_WARMUP");
    }
}
