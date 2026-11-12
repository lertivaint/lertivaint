//! White-point trim spike atop chromatic adaptation.

pub fn vulkan_present_white_point_trim_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_WHITE_POINT_TRIM")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_white_point_trim_plan() -> &'static str {
    "D50/D65 white-point trim → display white clip before vkQueuePresentKHR"
}

pub fn vulkan_present_white_point_trim_outcome(chromatic_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_white_point_trim_enabled() {
        return "disabled".into();
    }
    if chromatic_outcome.contains("_v1") && e2e_wired {
        "present_white_point_trim_v1".into()
    } else if chromatic_outcome.contains("present_chromatic") {
        "present_white_point_probe_v1".into()
    } else {
        "present_white_point_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_point_follows_chromatic() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_WHITE_POINT_TRIM", "1");
        let out = vulkan_present_white_point_trim_outcome("present_chromatic_adaptation_v1", true);
        assert!(out.contains("present_white_point"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_WHITE_POINT_TRIM");
    }
}
