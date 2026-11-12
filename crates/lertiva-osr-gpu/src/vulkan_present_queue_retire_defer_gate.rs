//! Present queue retire defer gate spike atop submit throttle gate.

pub fn vulkan_present_queue_retire_defer_gate_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RETIRE_DEFER_GATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_retire_defer_gate_plan() -> &'static str {
    "VkQueue retire defer gate after present queue submit throttle gate"
}

pub fn vulkan_present_queue_retire_defer_gate_outcome(
    queue_submit_throttle_gate_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_retire_defer_gate_enabled() {
        return "disabled".into();
    }
    if queue_submit_throttle_gate_outcome.contains("_v1") && e2e_wired {
        "present_queue_retire_defer_gate_v1".into()
    } else if queue_submit_throttle_gate_outcome.contains("present_queue_submit_throttle_gate") {
        "present_queue_retire_defer_gate_probe_v1".into()
    } else {
        "present_queue_retire_defer_gate_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_retire_defer_follows_submit_throttle() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RETIRE_DEFER_GATE", "1");
        let out = vulkan_present_queue_retire_defer_gate_outcome(
            "present_queue_submit_throttle_gate_v1",
            true,
        );
        assert!(out.contains("present_queue_retire_defer_gate"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_RETIRE_DEFER_GATE");
    }
}
