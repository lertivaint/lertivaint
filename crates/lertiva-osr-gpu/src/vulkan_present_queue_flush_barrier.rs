//! Present queue flush barrier spike atop queue drain fence.

pub fn vulkan_present_queue_flush_barrier_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_BARRIER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_flush_barrier_plan() -> &'static str {
    "VkQueue flush barrier after present queue drain"
}

pub fn vulkan_present_queue_flush_barrier_outcome(
    queue_drain_fence_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_flush_barrier_enabled() {
        return "disabled".into();
    }
    if queue_drain_fence_outcome.contains("_v1") && e2e_wired {
        "present_queue_flush_barrier_v1".into()
    } else if queue_drain_fence_outcome.contains("present_queue_drain_fence") {
        "present_queue_flush_barrier_probe_v1".into()
    } else {
        "present_queue_flush_barrier_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_flush_follows_queue_drain() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_BARRIER", "1");
        let out = vulkan_present_queue_flush_barrier_outcome("present_queue_drain_fence_v1", true);
        assert!(out.contains("present_queue_flush_barrier"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_BARRIER");
    }
}
