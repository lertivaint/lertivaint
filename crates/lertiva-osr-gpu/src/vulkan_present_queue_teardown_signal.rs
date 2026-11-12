//! Present queue teardown signal spike atop queue completion fence.

pub fn vulkan_present_queue_teardown_signal_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_SIGNAL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_teardown_signal_plan() -> &'static str {
    "VkQueue teardown signal after present queue completion fence"
}

pub fn vulkan_present_queue_teardown_signal_outcome(
    queue_completion_fence_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_teardown_signal_enabled() {
        return "disabled".into();
    }
    if queue_completion_fence_outcome.contains("_v1") && e2e_wired {
        "present_queue_teardown_signal_v1".into()
    } else if queue_completion_fence_outcome.contains("present_queue_completion_fence") {
        "present_queue_teardown_signal_probe_v1".into()
    } else {
        "present_queue_teardown_signal_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_teardown_follows_queue_completion() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_SIGNAL", "1");
        let out =
            vulkan_present_queue_teardown_signal_outcome("present_queue_completion_fence_v1", true);
        assert!(out.contains("present_queue_teardown_signal"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_SIGNAL");
    }
}
