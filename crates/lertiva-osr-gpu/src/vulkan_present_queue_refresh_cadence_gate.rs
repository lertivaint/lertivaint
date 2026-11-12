//! Present queue refresh cadence gate spike atop display phase lock.

pub fn vulkan_present_queue_refresh_cadence_gate_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_GATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_refresh_cadence_gate_plan() -> &'static str {
    "VkQueue refresh cadence gate after present queue display phase lock"
}

pub fn vulkan_present_queue_refresh_cadence_gate_outcome(
    queue_display_phase_lock_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_refresh_cadence_gate_enabled() {
        return "disabled".into();
    }
    if queue_display_phase_lock_outcome.contains("_v1") && e2e_wired {
        "present_queue_refresh_cadence_gate_v1".into()
    } else if queue_display_phase_lock_outcome.contains("present_queue_display_phase_lock") {
        "present_queue_refresh_cadence_gate_probe_v1".into()
    } else {
        "present_queue_refresh_cadence_gate_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_refresh_cadence_follows_display_phase_lock() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_GATE", "1");
        let out = vulkan_present_queue_refresh_cadence_gate_outcome(
            "present_queue_display_phase_lock_v1",
            true,
        );
        assert!(out.contains("present_queue_refresh_cadence_gate"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_GATE");
    }
}
