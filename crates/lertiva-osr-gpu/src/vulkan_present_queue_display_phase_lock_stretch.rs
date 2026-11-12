//! Present queue display phase lock stretch spike atop submit throttle stretch.

pub fn vulkan_present_queue_display_phase_lock_stretch_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_display_phase_lock_stretch_plan() -> &'static str {
    "VkQueue display phase lock stretch after submit throttle stretch (compositor gate path)"
}

pub fn vulkan_present_queue_display_phase_lock_stretch_outcome(
    queue_submit_throttle_stretch_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_display_phase_lock_stretch_enabled() {
        return "disabled".into();
    }
    if queue_submit_throttle_stretch_outcome.contains("_v1") && e2e_wired {
        "present_queue_display_phase_lock_stretch_v1".into()
    } else if queue_submit_throttle_stretch_outcome
        .contains("present_queue_submit_throttle_stretch")
    {
        "present_queue_display_phase_lock_stretch_probe_v1".into()
    } else {
        "present_queue_display_phase_lock_stretch_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_display_phase_lock_stretch_follows_submit_throttle() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK_STRETCH",
            "1",
        );
        let out = vulkan_present_queue_display_phase_lock_stretch_outcome(
            "present_queue_submit_throttle_stretch_v1",
            true,
        );
        assert!(out.contains("present_queue_display_phase_lock_stretch"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK_STRETCH");
    }
}
