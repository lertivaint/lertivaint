//! Batched vkFence recycle spike atop wait idle barrier.

pub fn vulkan_present_fence_recycle_batch_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE_BATCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_fence_recycle_batch_plan() -> &'static str {
    "vkFence batch recycle pool before vkQueuePresentKHR"
}

pub fn vulkan_present_fence_recycle_batch_outcome(
    wait_idle_barrier_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_fence_recycle_batch_enabled() {
        return "disabled".into();
    }
    if wait_idle_barrier_outcome.contains("_v1") && e2e_wired {
        "present_fence_recycle_batch_v1".into()
    } else if wait_idle_barrier_outcome.contains("present_wait_idle_barrier") {
        "present_fence_recycle_batch_probe_v1".into()
    } else {
        "present_fence_recycle_batch_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fence_recycle_batch_follows_wait_idle() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE_BATCH", "1");
        let out = vulkan_present_fence_recycle_batch_outcome("present_wait_idle_barrier_v1", true);
        assert!(out.contains("present_fence_recycle_batch"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE_BATCH");
    }
}
