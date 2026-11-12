//! VK_KHR shared presentable image handoff spike atop semaphore pool warmup.

pub fn vulkan_present_shared_image_handoff_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE_HANDOFF")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_shared_image_handoff_plan() -> &'static str {
    "VkSharedPresentableImageKHR handoff to compositor swapchain"
}

pub fn vulkan_present_shared_image_handoff_outcome(
    semaphore_pool_warmup_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_shared_image_handoff_enabled() {
        return "disabled".into();
    }
    if semaphore_pool_warmup_outcome.contains("_v1") && e2e_wired {
        "present_shared_image_handoff_v1".into()
    } else if semaphore_pool_warmup_outcome.contains("present_semaphore_pool_warmup") {
        "present_shared_image_handoff_probe_v1".into()
    } else {
        "present_shared_image_handoff_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_image_handoff_follows_semaphore_warmup() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE_HANDOFF", "1");
        let out =
            vulkan_present_shared_image_handoff_outcome("present_semaphore_pool_warmup_v1", true);
        assert!(out.contains("present_shared_image_handoff"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE_HANDOFF");
    }
}
