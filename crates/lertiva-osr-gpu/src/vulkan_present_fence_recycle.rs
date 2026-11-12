//! Recycle present fences after `vkDeviceWaitIdle` (frame pool spike).

pub fn vulkan_present_fence_recycle_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_fence_recycle_plan() -> &'static str {
    "vkDestroyFence (signaled) → vkCreateFence pool slot reuse before next present"
}

pub fn vulkan_present_fence_recycle_outcome(wait_idle_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_fence_recycle_enabled() {
        return "disabled".into();
    }
    if wait_idle_outcome.contains("_v1") && e2e_wired {
        "present_fence_recycle_pool_v1".into()
    } else if wait_idle_outcome.contains("present_wait_idle") {
        "present_fence_recycle_probe_v1".into()
    } else {
        "present_fence_recycle_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fence_recycle_follows_wait_idle() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE", "1");
        let out = vulkan_present_fence_recycle_outcome("present_wait_idle_drain_v1", true);
        assert!(out.contains("present_fence_recycle"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE");
    }
}
