//! Contrast reserve spike atop white-point trim.

pub fn vulkan_present_contrast_reserve_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_CONTRAST_RESERVE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_contrast_reserve_plan() -> &'static str {
    "HDR contrast headroom clamp before vkQueuePresentKHR"
}

pub fn vulkan_present_contrast_reserve_outcome(
    white_point_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_contrast_reserve_enabled() {
        return "disabled".into();
    }
    if white_point_outcome.contains("_v1") && e2e_wired {
        "present_contrast_reserve_v1".into()
    } else if white_point_outcome.contains("present_white_point") {
        "present_contrast_probe_v1".into()
    } else {
        "present_contrast_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_follows_white_point() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_CONTRAST_RESERVE", "1");
        let out = vulkan_present_contrast_reserve_outcome("present_white_point_trim_v1", true);
        assert!(out.contains("present_contrast"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_CONTRAST_RESERVE");
    }
}
