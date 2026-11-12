//! SDR fallback tone curve spike atop HLG OOTF.

pub fn vulkan_present_sdr_fallback_curve_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_SDR_FALLBACK_CURVE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_sdr_fallback_curve_plan() -> &'static str {
    "SDR fallback gamma curve before vkQueuePresentKHR"
}

pub fn vulkan_present_sdr_fallback_curve_outcome(hlg_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_sdr_fallback_curve_enabled() {
        return "disabled".into();
    }
    if hlg_outcome.contains("_v1") && e2e_wired {
        "present_sdr_fallback_curve_v1".into()
    } else if hlg_outcome.contains("present_hlg") {
        "present_sdr_fallback_probe_v1".into()
    } else {
        "present_sdr_fallback_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sdr_fallback_follows_hlg() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_SDR_FALLBACK_CURVE", "1");
        let out = vulkan_present_sdr_fallback_curve_outcome("present_hlg_ootf_v1", true);
        assert!(out.contains("present_sdr_fallback"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_SDR_FALLBACK_CURVE");
    }
}
