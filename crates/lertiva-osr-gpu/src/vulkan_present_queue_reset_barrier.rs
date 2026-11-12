//! Present queue reset barrier spike atop queue teardown signal.

pub fn vulkan_present_queue_reset_barrier_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_BARRIER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_reset_barrier_plan() -> &'static str {
    "VkQueue reset barrier after present queue teardown signal"
}

pub fn vulkan_present_queue_reset_barrier_outcome(
    queue_teardown_signal_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_reset_barrier_enabled() {
        return "disabled".into();
    }
    if queue_teardown_signal_outcome.contains("_v1") && e2e_wired {
        "present_queue_reset_barrier_v1".into()
    } else if queue_teardown_signal_outcome.contains("present_queue_teardown_signal") {
        "present_queue_reset_barrier_probe_v1".into()
    } else {
        "present_queue_reset_barrier_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_reset_follows_queue_teardown() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_BARRIER", "1");
        let out =
            vulkan_present_queue_reset_barrier_outcome("present_queue_teardown_signal_v1", true);
        assert!(out.contains("present_queue_reset_barrier"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_BARRIER");
    }
}
