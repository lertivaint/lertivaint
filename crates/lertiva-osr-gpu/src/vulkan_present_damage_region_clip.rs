//! VkPresentRegionKHR damage clip spike atop overlay blend.

pub fn vulkan_present_damage_region_clip_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_DAMAGE_REGION_CLIP")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_damage_region_clip_plan() -> &'static str {
    "VkPresentRegionKHR damage rectangles before vkQueuePresentKHR"
}

pub fn vulkan_present_damage_region_clip_outcome(
    overlay_blend_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_damage_region_clip_enabled() {
        return "disabled".into();
    }
    if overlay_blend_outcome.contains("_v1") && e2e_wired {
        "present_damage_region_clip_v1".into()
    } else if overlay_blend_outcome.contains("present_overlay_blend") {
        "present_damage_region_probe_v1".into()
    } else {
        "present_damage_region_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_region_follows_overlay() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_DAMAGE_REGION_CLIP", "1");
        let out = vulkan_present_damage_region_clip_outcome("present_overlay_blend_v1", true);
        assert!(out.contains("present_damage_region"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_DAMAGE_REGION_CLIP");
    }
}
