//! Present queue completion fence spike atop queue idle signal.

pub fn vulkan_present_queue_completion_fence_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_FENCE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_completion_fence_plan() -> &'static str {
    "VkQueue completion fence after present queue idle signal"
}

pub fn vulkan_present_queue_completion_fence_outcome(
    queue_idle_signal_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_completion_fence_enabled() {
        return "disabled".into();
    }
    if queue_idle_signal_outcome.contains("_v1") && e2e_wired {
        "present_queue_completion_fence_v1".into()
    } else if queue_idle_signal_outcome.contains("present_queue_idle_signal") {
        "present_queue_completion_fence_probe_v1".into()
    } else {
        "present_queue_completion_fence_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_completion_follows_queue_idle() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_FENCE", "1");
        let out =
            vulkan_present_queue_completion_fence_outcome("present_queue_idle_signal_v1", true);
        assert!(out.contains("present_queue_completion_fence"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_FENCE");
    }
}
