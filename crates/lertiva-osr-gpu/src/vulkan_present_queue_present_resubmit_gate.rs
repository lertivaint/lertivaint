//! Present queue present resubmit gate spike atop queue submit relink handshake.

pub fn vulkan_present_queue_present_resubmit_gate_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_present_resubmit_gate_plan() -> &'static str {
    "VkQueue present resubmit gate after present queue submit relink handshake"
}

pub fn vulkan_present_queue_present_resubmit_gate_outcome(
    queue_submit_relink_handshake_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_present_resubmit_gate_enabled() {
        return "disabled".into();
    }
    if queue_submit_relink_handshake_outcome.contains("_v1") && e2e_wired {
        "present_queue_present_resubmit_gate_v1".into()
    } else if queue_submit_relink_handshake_outcome
        .contains("present_queue_submit_relink_handshake")
    {
        "present_queue_present_resubmit_gate_probe_v1".into()
    } else {
        "present_queue_present_resubmit_gate_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_present_resubmit_follows_submit_relink() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE", "1");
        let out = vulkan_present_queue_present_resubmit_gate_outcome(
            "present_queue_submit_relink_handshake_v1",
            true,
        );
        assert!(out.contains("present_queue_present_resubmit_gate"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE");
    }
}
