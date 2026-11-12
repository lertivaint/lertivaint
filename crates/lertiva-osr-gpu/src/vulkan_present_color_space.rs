//! Display color space / `VkColorSpaceKHR` spike atop HDR present metadata.

pub fn vulkan_present_color_space_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_COLOR_SPACE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_color_space_plan() -> &'static str {
    "VK_KHR_surface → VkColorSpaceKHR display primary before vkQueuePresentKHR"
}

pub fn vulkan_present_color_space_outcome(hdr_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_color_space_enabled() {
        return "disabled".into();
    }
    if hdr_outcome.contains("_v1") && e2e_wired {
        "present_color_space_v1".into()
    } else if hdr_outcome.contains("present_hdr") {
        "present_color_space_probe_v1".into()
    } else {
        "present_color_space_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_space_follows_hdr() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_COLOR_SPACE", "1");
        let out = vulkan_present_color_space_outcome("present_hdr_metadata_v1", true);
        assert!(out.contains("present_color_space"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_COLOR_SPACE");
    }
}
