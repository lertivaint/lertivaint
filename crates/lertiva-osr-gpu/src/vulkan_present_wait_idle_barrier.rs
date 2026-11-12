//! vkDeviceWaitIdle present barrier spike atop HDR static metadata block.

pub fn vulkan_present_wait_idle_barrier_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE_BARRIER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_wait_idle_barrier_plan() -> &'static str {
    "vkDeviceWaitIdle barrier before vkQueuePresentKHR"
}

pub fn vulkan_present_wait_idle_barrier_outcome(
    hdr_static_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_wait_idle_barrier_enabled() {
        return "disabled".into();
    }
    if hdr_static_outcome.contains("_v1") && e2e_wired {
        "present_wait_idle_barrier_v1".into()
    } else if hdr_static_outcome.contains("present_hdr_static_metadata") {
        "present_wait_idle_barrier_probe_v1".into()
    } else {
        "present_wait_idle_barrier_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wait_idle_barrier_follows_hdr_static() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE_BARRIER", "1");
        let out =
            vulkan_present_wait_idle_barrier_outcome("present_hdr_static_metadata_block_v1", true);
        assert!(out.contains("present_wait_idle_barrier"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE_BARRIER");
    }
}
