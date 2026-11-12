//! `VkPresentRegionKHR` / `VkPresentRegionKHR.rectangles` spike (after swapchain recreate).

pub fn vulkan_present_region_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_REGION")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_region_plan() -> &'static str {
    "VkPresentInfoKHR.pNext → VkPresentRegionKHR { rectangleCount, pRectangles }"
}

pub fn vulkan_present_region_outcome(recreate_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_region_enabled() {
        return "disabled".into();
    }
    if recreate_outcome.contains("_v1") && e2e_wired {
        "present_region_damage_rect_v1".into()
    } else if recreate_outcome.contains("swapchain_recreate") {
        "present_region_probe_v1".into()
    } else {
        "present_region_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_follows_recreate() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_REGION", "1");
        let out = vulkan_present_region_outcome("swapchain_recreate_out_of_date_v1", true);
        assert!(out.contains("present_region"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_REGION");
    }
}
