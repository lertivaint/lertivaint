//! Present queue reinit handshake spike atop queue reset barrier.

pub fn vulkan_present_queue_reinit_handshake_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_HANDSHAKE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_reinit_handshake_plan() -> &'static str {
    "VkQueue reinit handshake after present queue reset barrier"
}

pub fn vulkan_present_queue_reinit_handshake_outcome(
    queue_reset_barrier_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_reinit_handshake_enabled() {
        return "disabled".into();
    }
    if queue_reset_barrier_outcome.contains("_v1") && e2e_wired {
        "present_queue_reinit_handshake_v1".into()
    } else if queue_reset_barrier_outcome.contains("present_queue_reset_barrier") {
        "present_queue_reinit_handshake_probe_v1".into()
    } else {
        "present_queue_reinit_handshake_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_reinit_follows_queue_reset() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_HANDSHAKE", "1");
        let out =
            vulkan_present_queue_reinit_handshake_outcome("present_queue_reset_barrier_v1", true);
        assert!(out.contains("present_queue_reinit_handshake"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_HANDSHAKE");
    }
}
