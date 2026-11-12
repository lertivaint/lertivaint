//! HDR metadata / `VkHdrMetadataEXT` spike atop compositor present path.

pub fn vulkan_present_hdr_metadata_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_HDR_METADATA")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_hdr_metadata_plan() -> &'static str {
    "VK_EXT_hdr_metadata → SMPTE ST2086 mastering before vkQueuePresentKHR"
}

pub fn vulkan_present_hdr_metadata_outcome(compositor_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_hdr_metadata_enabled() {
        return "disabled".into();
    }
    if compositor_outcome.contains("_v1") && e2e_wired {
        "present_hdr_metadata_v1".into()
    } else if compositor_outcome.contains("present_compositor") {
        "present_hdr_probe_v1".into()
    } else {
        "present_hdr_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hdr_follows_compositor() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_HDR_METADATA", "1");
        let out = vulkan_present_hdr_metadata_outcome("present_compositor_layer_v1", true);
        assert!(out.contains("present_hdr"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_HDR_METADATA");
    }
}
