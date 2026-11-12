//! Present queue teardown stretch spike atop signal stretch.

pub fn vulkan_present_queue_teardown_stretch_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_teardown_stretch_plan() -> &'static str {
    "VkQueue teardown stretch after present queue signal stretch"
}

pub fn vulkan_present_queue_teardown_stretch_outcome(
    queue_signal_stretch_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_teardown_stretch_enabled() {
        return "disabled".into();
    }
    if queue_signal_stretch_outcome.contains("_v1") && e2e_wired {
        "present_queue_teardown_stretch_v1".into()
    } else if queue_signal_stretch_outcome.contains("present_queue_signal_stretch") {
        "present_queue_teardown_stretch_probe_v1".into()
    } else {
        "present_queue_teardown_stretch_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_teardown_stretch_follows_signal() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_STRETCH", "1");
        let out =
            vulkan_present_queue_teardown_stretch_outcome("present_queue_signal_stretch_v1", true);
        assert!(out.contains("present_queue_teardown_stretch"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_STRETCH");
    }
}
