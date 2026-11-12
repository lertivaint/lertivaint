//! `VkSurfaceCapabilitiesKHR` / swapchain extent spike (after WSI surface).

pub fn vulkan_swapchain_extent_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_SWAPCHAIN_EXTENT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_swapchain_extent_plan() -> &'static str {
    "vkGetPhysicalDeviceSurfaceCapabilitiesKHR → currentExtent + vkCreateSwapchainKHR(imageExtent)"
}

pub fn vulkan_swapchain_extent_outcome(wsi_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_swapchain_extent_enabled() {
        return "disabled".into();
    }
    if wsi_outcome.contains("_v1") && e2e_wired {
        "swapchain_extent_surface_v1".into()
    } else if wsi_outcome.contains("wsi_surface") {
        "swapchain_extent_probe_v1".into()
    } else {
        "swapchain_extent_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extent_follows_wsi() {
        std::env::set_var("LERTIVAINT_VULKAN_SWAPCHAIN_EXTENT", "1");
        let out = vulkan_swapchain_extent_outcome("wsi_surface_wayland_v1", true);
        assert!(out.contains("swapchain_extent"));
        std::env::remove_var("LERTIVAINT_VULKAN_SWAPCHAIN_EXTENT");
    }
}
