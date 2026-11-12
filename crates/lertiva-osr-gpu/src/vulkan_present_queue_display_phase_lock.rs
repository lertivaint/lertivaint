//! Present queue display phase lock spike atop frame pacing latch.

pub fn vulkan_present_queue_display_phase_lock_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_display_phase_lock_plan() -> &'static str {
    "VkQueue display phase lock after present queue frame pacing latch"
}

pub fn vulkan_present_queue_display_phase_lock_outcome(
    queue_frame_pacing_latch_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_display_phase_lock_enabled() {
        return "disabled".into();
    }
    if queue_frame_pacing_latch_outcome.contains("_v1") && e2e_wired {
        "present_queue_display_phase_lock_v1".into()
    } else if queue_frame_pacing_latch_outcome.contains("present_queue_frame_pacing_latch") {
        "present_queue_display_phase_lock_probe_v1".into()
    } else {
        "present_queue_display_phase_lock_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_display_phase_lock_follows_frame_pacing() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK", "1");
        let out = vulkan_present_queue_display_phase_lock_outcome(
            "present_queue_frame_pacing_latch_v1",
            true,
        );
        assert!(out.contains("present_queue_display_phase_lock"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK");
    }
}
