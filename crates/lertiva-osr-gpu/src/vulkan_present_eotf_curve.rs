//! EOTF / PQ curve spike atop gamma ramp present path.

pub fn vulkan_present_eotf_curve_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_EOTF_CURVE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_eotf_curve_plan() -> &'static str {
    "ST2084 EOTF → display transfer before vkQueuePresentKHR"
}

pub fn vulkan_present_eotf_curve_outcome(gamma_ramp_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_eotf_curve_enabled() {
        return "disabled".into();
    }
    if gamma_ramp_outcome.contains("_v1") && e2e_wired {
        "present_eotf_curve_v1".into()
    } else if gamma_ramp_outcome.contains("present_gamma_ramp") {
        "present_eotf_probe_v1".into()
    } else {
        "present_eotf_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eotf_follows_gamma() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_EOTF_CURVE", "1");
        let out = vulkan_present_eotf_curve_outcome("present_gamma_ramp_v1", true);
        assert!(out.contains("present_eotf"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_EOTF_CURVE");
    }
}
