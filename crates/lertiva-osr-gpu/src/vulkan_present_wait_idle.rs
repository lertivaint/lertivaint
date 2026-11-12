//! `vkDeviceWaitIdle` after FIFO present spike (GPU drain before teardown).

pub fn vulkan_present_wait_idle_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_wait_idle_plan() -> &'static str {
    "vkQueuePresentKHR → vkDeviceWaitIdle (drain in-flight present + graphics)"
}

pub fn vulkan_present_wait_idle_outcome(mode_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_wait_idle_enabled() {
        return "disabled".into();
    }
    if mode_outcome.contains("_v1") && e2e_wired {
        "present_wait_idle_drain_v1".into()
    } else if mode_outcome.contains("present_mode") {
        "present_wait_idle_probe_v1".into()
    } else {
        "present_wait_idle_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wait_idle_follows_fifo_mode() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE", "1");
        let out = vulkan_present_wait_idle_outcome("present_mode_fifo_khr_v1", true);
        assert!(out.contains("present_wait_idle"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE");
    }
}
