//! Chromatic adaptation (Bradford) spike atop wide-gamut matrix.

pub fn vulkan_present_chromatic_adaptation_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_CHROMATIC_ADAPTATION")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_chromatic_adaptation_plan() -> &'static str {
    "Bradford CAT → white point match before vkQueuePresentKHR"
}

pub fn vulkan_present_chromatic_adaptation_outcome(
    wide_gamut_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_chromatic_adaptation_enabled() {
        return "disabled".into();
    }
    if wide_gamut_outcome.contains("_v1") && e2e_wired {
        "present_chromatic_adaptation_v1".into()
    } else if wide_gamut_outcome.contains("present_wide_gamut") {
        "present_chromatic_probe_v1".into()
    } else {
        "present_chromatic_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chromatic_follows_wide_gamut() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_CHROMATIC_ADAPTATION", "1");
        let out = vulkan_present_chromatic_adaptation_outcome("present_wide_gamut_matrix_v1", true);
        assert!(out.contains("present_chromatic"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_CHROMATIC_ADAPTATION");
    }
}
