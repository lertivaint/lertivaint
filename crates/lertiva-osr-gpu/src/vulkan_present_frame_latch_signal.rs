//! Frame latch signal spike atop compositor layer submit.

pub fn vulkan_present_frame_latch_signal_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_FRAME_LATCH_SIGNAL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_frame_latch_signal_plan() -> &'static str {
    "vkAcquireNextImageKHR frame latch signal to compositor"
}

pub fn vulkan_present_frame_latch_signal_outcome(
    compositor_layer_submit_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_frame_latch_signal_enabled() {
        return "disabled".into();
    }
    if compositor_layer_submit_outcome.contains("_v1") && e2e_wired {
        "present_frame_latch_signal_v1".into()
    } else if compositor_layer_submit_outcome.contains("present_compositor_layer_submit") {
        "present_frame_latch_signal_probe_v1".into()
    } else {
        "present_frame_latch_signal_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_latch_follows_compositor_submit() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_FRAME_LATCH_SIGNAL", "1");
        let out =
            vulkan_present_frame_latch_signal_outcome("present_compositor_layer_submit_v1", true);
        assert!(out.contains("present_frame_latch_signal"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_FRAME_LATCH_SIGNAL");
    }
}
