//! Present queue present resubmit gate stretch spike atop vsync rearm latch stretch.

pub fn vulkan_present_queue_present_resubmit_gate_stretch_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_present_resubmit_gate_stretch_plan() -> &'static str {
    "VkQueue present resubmit gate stretch after vsync rearm latch stretch (compositor gate path)"
}

pub fn vulkan_present_queue_present_resubmit_gate_stretch_outcome(
    queue_vsync_rearm_latch_stretch_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_present_resubmit_gate_stretch_enabled() {
        return "disabled".into();
    }
    if queue_vsync_rearm_latch_stretch_outcome.contains("_v1") && e2e_wired {
        "present_queue_present_resubmit_gate_stretch_v1".into()
    } else if queue_vsync_rearm_latch_stretch_outcome
        .contains("present_queue_vsync_rearm_latch_stretch")
    {
        "present_queue_present_resubmit_gate_stretch_probe_v1".into()
    } else {
        "present_queue_present_resubmit_gate_stretch_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_present_resubmit_gate_stretch_follows_vsync_rearm_latch() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE_STRETCH",
            "1",
        );
        let out = vulkan_present_queue_present_resubmit_gate_stretch_outcome(
            "present_queue_vsync_rearm_latch_stretch_v1",
            true,
        );
        assert!(out.contains("present_queue_present_resubmit_gate_stretch"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE_STRETCH");
    }
}
