//! Display mapping 3D LUT spike atop SDR fallback curve.

pub fn vulkan_present_display_mapping_lut_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_DISPLAY_MAPPING_LUT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_display_mapping_lut_plan() -> &'static str {
    "Display mapping 3D LUT before vkQueuePresentKHR"
}

pub fn vulkan_present_display_mapping_lut_outcome(
    sdr_fallback_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_display_mapping_lut_enabled() {
        return "disabled".into();
    }
    if sdr_fallback_outcome.contains("_v1") && e2e_wired {
        "present_display_mapping_lut_v1".into()
    } else if sdr_fallback_outcome.contains("present_sdr_fallback") {
        "present_display_lut_probe_v1".into()
    } else {
        "present_display_lut_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_lut_follows_sdr_fallback() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_DISPLAY_MAPPING_LUT", "1");
        let out = vulkan_present_display_mapping_lut_outcome("present_sdr_fallback_curve_v1", true);
        assert!(out.contains("present_display"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_DISPLAY_MAPPING_LUT");
    }
}
