//! Perceptual quantizer (PQ/ST.2084) spike atop contrast reserve.

pub fn vulkan_present_perceptual_quantizer_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_PERCEPTUAL_QUANTIZER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_perceptual_quantizer_plan() -> &'static str {
    "ST.2084 PQ encode before vkQueuePresentKHR"
}

pub fn vulkan_present_perceptual_quantizer_outcome(
    contrast_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_perceptual_quantizer_enabled() {
        return "disabled".into();
    }
    if contrast_outcome.contains("_v1") && e2e_wired {
        "present_perceptual_quantizer_v1".into()
    } else if contrast_outcome.contains("present_contrast") {
        "present_pq_probe_v1".into()
    } else {
        "present_pq_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pq_follows_contrast() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_PERCEPTUAL_QUANTIZER", "1");
        let out = vulkan_present_perceptual_quantizer_outcome("present_contrast_reserve_v1", true);
        assert!(out.contains("present_perceptual"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_PERCEPTUAL_QUANTIZER");
    }
}
