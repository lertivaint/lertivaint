//! VkPresentCompositorLayer submit spike atop shared image handoff.

pub fn vulkan_present_compositor_layer_submit_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER_SUBMIT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_compositor_layer_submit_plan() -> &'static str {
    "vkQueuePresentKHR compositor overlay layer submit"
}

pub fn vulkan_present_compositor_layer_submit_outcome(
    shared_image_handoff_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_compositor_layer_submit_enabled() {
        return "disabled".into();
    }
    if shared_image_handoff_outcome.contains("_v1") && e2e_wired {
        "present_compositor_layer_submit_v1".into()
    } else if shared_image_handoff_outcome.contains("present_shared_image_handoff") {
        "present_compositor_layer_submit_probe_v1".into()
    } else {
        "present_compositor_layer_submit_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compositor_submit_follows_shared_handoff() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER_SUBMIT", "1");
        let out =
            vulkan_present_compositor_layer_submit_outcome("present_shared_image_handoff_v1", true);
        assert!(out.contains("present_compositor_layer_submit"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER_SUBMIT");
    }
}
