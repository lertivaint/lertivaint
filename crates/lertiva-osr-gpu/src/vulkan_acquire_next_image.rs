//! `vkAcquireNextImageKHR` surface swapchain spike.

pub fn vulkan_acquire_next_image_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_ACQUIRE_NEXT_IMAGE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_acquire_next_image_plan() -> &'static str {
    "vkAcquireNextImageKHR(swapchain, UINT64_MAX, imageAvailableSemaphore, fence, &imageIndex)"
}

pub fn vulkan_acquire_next_image_outcome(present_sync_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_acquire_next_image_enabled() {
        return "disabled".into();
    }
    if present_sync_outcome.contains("v1") && e2e_wired {
        "acquire_next_image_surface_v1".into()
    } else if present_sync_outcome.contains("v1") {
        "acquire_next_image_surface_probe_v1".into()
    } else {
        "acquire_next_image_surface_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acquire_follows_present_sync() {
        std::env::set_var("LERTIVAINT_VULKAN_ACQUIRE_NEXT_IMAGE", "1");
        let out = vulkan_acquire_next_image_outcome("present_sync_fence_semaphore_v1", true);
        assert!(out.contains("_v1"));
        std::env::remove_var("LERTIVAINT_VULKAN_ACQUIRE_NEXT_IMAGE");
    }
}
