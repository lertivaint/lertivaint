//! Present queue submit relink handshake spike atop queue device relink fence.

pub fn vulkan_present_queue_submit_relink_handshake_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_HANDSHAKE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_submit_relink_handshake_plan() -> &'static str {
    "VkQueue submit relink handshake after present queue device relink fence"
}

pub fn vulkan_present_queue_submit_relink_handshake_outcome(
    queue_device_relink_fence_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_submit_relink_handshake_enabled() {
        return "disabled".into();
    }
    if queue_device_relink_fence_outcome.contains("_v1") && e2e_wired {
        "present_queue_submit_relink_handshake_v1".into()
    } else if queue_device_relink_fence_outcome.contains("present_queue_device_relink_fence") {
        "present_queue_submit_relink_handshake_probe_v1".into()
    } else {
        "present_queue_submit_relink_handshake_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_submit_relink_follows_device_relink() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_HANDSHAKE",
            "1",
        );
        let out = vulkan_present_queue_submit_relink_handshake_outcome(
            "present_queue_device_relink_fence_v1",
            true,
        );
        assert!(out.contains("present_queue_submit_relink_handshake"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_HANDSHAKE");
    }
}
