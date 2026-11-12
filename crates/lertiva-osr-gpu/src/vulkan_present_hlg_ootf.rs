//! Hybrid log-gamma OOTF spike atop perceptual quantizer.

pub fn vulkan_present_hlg_ootf_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_HLG_OOTF")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_hlg_ootf_plan() -> &'static str {
    "BT.2100 HLG OOTF before vkQueuePresentKHR"
}

pub fn vulkan_present_hlg_ootf_outcome(pq_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_hlg_ootf_enabled() {
        return "disabled".into();
    }
    if pq_outcome.contains("_v1") && e2e_wired {
        "present_hlg_ootf_v1".into()
    } else if pq_outcome.contains("present_perceptual") || pq_outcome.contains("present_pq") {
        "present_hlg_probe_v1".into()
    } else {
        "present_hlg_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hlg_follows_pq() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_HLG_OOTF", "1");
        let out = vulkan_present_hlg_ootf_outcome("present_perceptual_quantizer_v1", true);
        assert!(out.contains("present_hlg"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_HLG_OOTF");
    }
}
