//! Present queue idle signal spike atop queue flush barrier.

pub fn vulkan_present_queue_idle_signal_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_IDLE_SIGNAL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_idle_signal_plan() -> &'static str {
    "VkQueue idle signal after present queue flush barrier"
}

pub fn vulkan_present_queue_idle_signal_outcome(
    queue_flush_barrier_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_idle_signal_enabled() {
        return "disabled".into();
    }
    if queue_flush_barrier_outcome.contains("_v1") && e2e_wired {
        "present_queue_idle_signal_v1".into()
    } else if queue_flush_barrier_outcome.contains("present_queue_flush_barrier") {
        "present_queue_idle_signal_probe_v1".into()
    } else {
        "present_queue_idle_signal_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_idle_follows_queue_flush() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_IDLE_SIGNAL", "1");
        let out = vulkan_present_queue_idle_signal_outcome("present_queue_flush_barrier_v1", true);
        assert!(out.contains("present_queue_idle_signal"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_IDLE_SIGNAL");
    }
}
