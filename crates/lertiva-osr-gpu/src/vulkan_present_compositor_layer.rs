//! Compositor layer / `VkLayerSettingsEXT` spike atop shared presentable image.

pub fn vulkan_present_compositor_layer_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_compositor_layer_plan() -> &'static str {
    "VK_LAYER_KHR_vulkan_present → compositor overlay plane before vkQueuePresentKHR"
}

pub fn vulkan_present_compositor_layer_outcome(
    shared_image_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_compositor_layer_enabled() {
        return "disabled".into();
    }
    if shared_image_outcome.contains("_v1") && e2e_wired {
        "present_compositor_layer_v1".into()
    } else if shared_image_outcome.contains("present_shared_image") {
        "present_compositor_probe_v1".into()
    } else {
        "present_compositor_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compositor_follows_shared_image() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER", "1");
        let out = vulkan_present_compositor_layer_outcome("present_shared_image_khr_v1", true);
        assert!(out.contains("present_compositor"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER");
    }
}
