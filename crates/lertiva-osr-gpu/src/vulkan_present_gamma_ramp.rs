//! Gamma ramp / `VkGammaRamp` spike atop display color space.

pub fn vulkan_present_gamma_ramp_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_GAMMA_RAMP")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_gamma_ramp_plan() -> &'static str {
    "VK_KHR_swapchain → VkGammaRamp lookup before vkQueuePresentKHR"
}

pub fn vulkan_present_gamma_ramp_outcome(color_space_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_gamma_ramp_enabled() {
        return "disabled".into();
    }
    if color_space_outcome.contains("_v1") && e2e_wired {
        "present_gamma_ramp_v1".into()
    } else if color_space_outcome.contains("present_color_space") {
        "present_gamma_ramp_probe_v1".into()
    } else {
        "present_gamma_ramp_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gamma_follows_color_space() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_GAMMA_RAMP", "1");
        let out = vulkan_present_gamma_ramp_outcome("present_color_space_v1", true);
        assert!(out.contains("present_gamma_ramp"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_GAMMA_RAMP");
    }
}
