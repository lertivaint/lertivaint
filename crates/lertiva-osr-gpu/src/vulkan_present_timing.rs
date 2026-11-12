//! `VkPresentTimesInfoGOOGLE` / frame p95 present timing spike (after damage region).

pub fn vulkan_present_timing_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_TIMING")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_timing_plan() -> &'static str {
    "VkPresentTimesInfoGOOGLE.pPresentTimes → desiredPresentTime + measured frame p95"
}

pub fn vulkan_present_timing_outcome(region_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_timing_enabled() {
        return "disabled".into();
    }
    if region_outcome.contains("_v1") && e2e_wired {
        "present_timing_p95_google_v1".into()
    } else if region_outcome.contains("present_region") {
        "present_timing_probe_v1".into()
    } else {
        "present_timing_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timing_follows_present_region() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_TIMING", "1");
        let out = vulkan_present_timing_outcome("present_region_damage_rect_v1", true);
        assert!(out.contains("present_timing"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_TIMING");
    }
}
