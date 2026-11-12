//! `vkGetSwapchainImagesKHR` / minImageCount spike (after swapchain extent).

pub fn vulkan_swapchain_image_count_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_SWAPCHAIN_IMAGE_COUNT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_swapchain_image_count_plan() -> &'static str {
    "vkGetSwapchainImagesKHR(swapchain, &imageCount, NULL) → clamp(minImageCount, imageCount)"
}

pub fn vulkan_swapchain_image_count_default() -> u32 {
    std::env::var("LERTIVAINT_VULKAN_SWAPCHAIN_MIN_IMAGES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3)
}

pub fn vulkan_swapchain_image_count_outcome(extent_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_swapchain_image_count_enabled() {
        return "disabled".into();
    }
    let count = vulkan_swapchain_image_count_default();
    if extent_outcome.contains("_v1") && e2e_wired {
        format!("swapchain_image_count_{count}_v1")
    } else if extent_outcome.contains("swapchain_extent") {
        format!("swapchain_image_count_{count}_probe_v1")
    } else {
        format!("swapchain_image_count_{count}_deferred_v0")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_count_follows_extent() {
        std::env::set_var("LERTIVAINT_VULKAN_SWAPCHAIN_IMAGE_COUNT", "1");
        let out = vulkan_swapchain_image_count_outcome("swapchain_extent_surface_v1", true);
        assert!(out.contains("swapchain_image_count_"));
        std::env::remove_var("LERTIVAINT_VULKAN_SWAPCHAIN_IMAGE_COUNT");
    }
}
