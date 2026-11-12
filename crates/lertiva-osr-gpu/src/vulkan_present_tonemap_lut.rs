//! Tonemap LUT spike atop EOTF present path.

pub fn vulkan_present_tonemap_lut_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_TONEMAP_LUT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_tonemap_lut_plan() -> &'static str {
    "3D LUT → HDR→SDR tonemap before vkQueuePresentKHR"
}

pub fn vulkan_present_tonemap_lut_outcome(eotf_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_tonemap_lut_enabled() {
        return "disabled".into();
    }
    if eotf_outcome.contains("_v1") && e2e_wired {
        "present_tonemap_lut_v1".into()
    } else if eotf_outcome.contains("present_eotf") {
        "present_tonemap_probe_v1".into()
    } else {
        "present_tonemap_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tonemap_follows_eotf() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_TONEMAP_LUT", "1");
        let out = vulkan_present_tonemap_lut_outcome("present_eotf_curve_v1", true);
        assert!(out.contains("present_tonemap"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_TONEMAP_LUT");
    }
}
