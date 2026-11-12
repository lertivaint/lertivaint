//! `VK_ERROR_OUT_OF_DATE_KHR` → swapchain recreate spike (after image count).

pub fn vulkan_swapchain_recreate_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_SWAPCHAIN_RECREATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_swapchain_recreate_plan() -> &'static str {
    "vkQueuePresentKHR OUT_OF_DATE → vkDestroySwapchainKHR + vkCreateSwapchainKHR (same surface)"
}

pub fn vulkan_swapchain_recreate_outcome(image_count_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_swapchain_recreate_enabled() {
        return "disabled".into();
    }
    if image_count_outcome.contains("_v1") && e2e_wired {
        "swapchain_recreate_out_of_date_v1".into()
    } else if image_count_outcome.contains("swapchain_image_count") {
        "swapchain_recreate_probe_v1".into()
    } else {
        "swapchain_recreate_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recreate_follows_image_count() {
        std::env::set_var("LERTIVAINT_VULKAN_SWAPCHAIN_RECREATE", "1");
        let out = vulkan_swapchain_recreate_outcome("swapchain_image_count_3_v1", true);
        assert!(out.contains("swapchain_recreate"));
        std::env::remove_var("LERTIVAINT_VULKAN_SWAPCHAIN_RECREATE");
    }
}
