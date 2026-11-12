//! Present queue compositor yield stretch spike atop present resubmit stretch.

pub fn vulkan_present_queue_compositor_yield_stretch_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_compositor_yield_stretch_plan() -> &'static str {
    "VkQueue compositor yield stretch after present resubmit stretch or present resubmit gate stretch"
}

pub fn vulkan_present_queue_compositor_yield_stretch_outcome(
    queue_present_resubmit_stretch_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_compositor_yield_stretch_enabled() {
        return "disabled".into();
    }
    if queue_present_resubmit_stretch_outcome.contains("_v1") && e2e_wired {
        "present_queue_compositor_yield_stretch_v1".into()
    } else if queue_present_resubmit_stretch_outcome
        .contains("present_queue_present_resubmit_gate_stretch")
        || queue_present_resubmit_stretch_outcome.contains("present_queue_present_resubmit_stretch")
    {
        "present_queue_compositor_yield_stretch_probe_v1".into()
    } else {
        "present_queue_compositor_yield_stretch_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_compositor_yield_stretch_follows_present_resubmit_gate() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_STRETCH",
            "1",
        );
        let out = vulkan_present_queue_compositor_yield_stretch_outcome(
            "present_queue_present_resubmit_gate_stretch_v1",
            true,
        );
        assert!(out.contains("present_queue_compositor_yield_stretch"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_STRETCH");
    }

    #[test]
    fn queue_compositor_yield_stretch_follows_present_resubmit() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_STRETCH",
            "1",
        );
        let out = vulkan_present_queue_compositor_yield_stretch_outcome(
            "present_queue_present_resubmit_stretch_v1",
            true,
        );
        assert!(out.contains("present_queue_compositor_yield_stretch"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_STRETCH");
    }
}
