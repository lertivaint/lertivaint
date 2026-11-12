//! Present queue vsync rearm latch spike atop present resubmit gate.

pub fn vulkan_present_queue_vsync_rearm_latch_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_vsync_rearm_latch_plan() -> &'static str {
    "VkQueue vsync rearm latch after present queue present resubmit gate"
}

pub fn vulkan_present_queue_vsync_rearm_latch_outcome(
    queue_present_resubmit_gate_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_vsync_rearm_latch_enabled() {
        return "disabled".into();
    }
    if queue_present_resubmit_gate_outcome.contains("_v1") && e2e_wired {
        "present_queue_vsync_rearm_latch_v1".into()
    } else if queue_present_resubmit_gate_outcome.contains("present_queue_present_resubmit_gate") {
        "present_queue_vsync_rearm_latch_probe_v1".into()
    } else {
        "present_queue_vsync_rearm_latch_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_vsync_rearm_follows_present_resubmit() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH", "1");
        let out = vulkan_present_queue_vsync_rearm_latch_outcome(
            "present_queue_present_resubmit_gate_v1",
            true,
        );
        assert!(out.contains("present_queue_vsync_rearm_latch"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH");
    }
}
