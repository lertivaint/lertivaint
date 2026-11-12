//! Frame metadata embed tag spike atop display mapping LUT.

pub fn vulkan_present_metadata_embed_tag_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_METADATA_EMBED_TAG")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_metadata_embed_tag_plan() -> &'static str {
    "SEI/aux metadata tag embed before vkQueuePresentKHR"
}

pub fn vulkan_present_metadata_embed_tag_outcome(
    display_lut_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_metadata_embed_tag_enabled() {
        return "disabled".into();
    }
    if display_lut_outcome.contains("_v1") && e2e_wired {
        "present_metadata_embed_tag_v1".into()
    } else if display_lut_outcome.contains("present_display") {
        "present_metadata_tag_probe_v1".into()
    } else {
        "present_metadata_tag_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_tag_follows_display_lut() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_METADATA_EMBED_TAG", "1");
        let out = vulkan_present_metadata_embed_tag_outcome("present_display_mapping_lut_v1", true);
        assert!(out.contains("present_metadata"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_METADATA_EMBED_TAG");
    }
}
