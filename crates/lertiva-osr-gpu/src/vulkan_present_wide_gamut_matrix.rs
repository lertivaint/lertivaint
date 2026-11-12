//! Wide-gamut RGB matrix spike atop tonemap LUT present path.

pub fn vulkan_present_wide_gamut_matrix_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_WIDE_GAMUT_MATRIX")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_wide_gamut_matrix_plan() -> &'static str {
    "BT.2020 → display primaries matrix before vkQueuePresentKHR"
}

pub fn vulkan_present_wide_gamut_matrix_outcome(tonemap_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_wide_gamut_matrix_enabled() {
        return "disabled".into();
    }
    if tonemap_outcome.contains("_v1") && e2e_wired {
        "present_wide_gamut_matrix_v1".into()
    } else if tonemap_outcome.contains("present_tonemap") {
        "present_wide_gamut_probe_v1".into()
    } else {
        "present_wide_gamut_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_gamut_follows_tonemap() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_WIDE_GAMUT_MATRIX", "1");
        let out = vulkan_present_wide_gamut_matrix_outcome("present_tonemap_lut_v1", true);
        assert!(out.contains("present_wide_gamut"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_WIDE_GAMUT_MATRIX");
    }
}
