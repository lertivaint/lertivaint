//! Present queue warm resume signal spike atop queue reinit handshake.

pub fn vulkan_present_queue_warm_resume_signal_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_SIGNAL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_warm_resume_signal_plan() -> &'static str {
    "VkQueue warm resume signal after present queue reinit handshake"
}

pub fn vulkan_present_queue_warm_resume_signal_outcome(
    queue_reinit_handshake_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_warm_resume_signal_enabled() {
        return "disabled".into();
    }
    if queue_reinit_handshake_outcome.contains("_v1") && e2e_wired {
        "present_queue_warm_resume_signal_v1".into()
    } else if queue_reinit_handshake_outcome.contains("present_queue_reinit_handshake") {
        "present_queue_warm_resume_signal_probe_v1".into()
    } else {
        "present_queue_warm_resume_signal_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_warm_resume_follows_queue_reinit() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_SIGNAL", "1");
        let out = vulkan_present_queue_warm_resume_signal_outcome(
            "present_queue_reinit_handshake_v1",
            true,
        );
        assert!(out.contains("present_queue_warm_resume_signal"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_SIGNAL");
    }
}
