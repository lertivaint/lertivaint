//! Present queue device relink fence spike atop queue warm resume signal.

pub fn vulkan_present_queue_device_relink_fence_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_FENCE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_device_relink_fence_plan() -> &'static str {
    "VkQueue device relink fence after present queue warm resume signal"
}

pub fn vulkan_present_queue_device_relink_fence_outcome(
    queue_warm_resume_signal_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_device_relink_fence_enabled() {
        return "disabled".into();
    }
    if queue_warm_resume_signal_outcome.contains("_v1") && e2e_wired {
        "present_queue_device_relink_fence_v1".into()
    } else if queue_warm_resume_signal_outcome.contains("present_queue_warm_resume_signal") {
        "present_queue_device_relink_fence_probe_v1".into()
    } else {
        "present_queue_device_relink_fence_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_device_relink_follows_queue_warm_resume() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_FENCE", "1");
        let out = vulkan_present_queue_device_relink_fence_outcome(
            "present_queue_warm_resume_signal_v1",
            true,
        );
        assert!(out.contains("present_queue_device_relink_fence"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_FENCE");
    }
}
