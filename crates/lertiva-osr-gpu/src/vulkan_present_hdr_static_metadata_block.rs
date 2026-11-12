//! Static HDR metadata block spike atop damage region clip.

pub fn vulkan_present_hdr_static_metadata_block_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_HDR_STATIC_METADATA_BLOCK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_hdr_static_metadata_block_plan() -> &'static str {
    "Static SMPTE ST 2086 metadata block before vkQueuePresentKHR"
}

pub fn vulkan_present_hdr_static_metadata_block_outcome(
    damage_region_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_hdr_static_metadata_block_enabled() {
        return "disabled".into();
    }
    if damage_region_outcome.contains("_v1") && e2e_wired {
        "present_hdr_static_metadata_block_v1".into()
    } else if damage_region_outcome.contains("present_damage_region") {
        "present_hdr_static_metadata_probe_v1".into()
    } else {
        "present_hdr_static_metadata_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hdr_static_metadata_follows_damage_region() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_HDR_STATIC_METADATA_BLOCK", "1");
        let out =
            vulkan_present_hdr_static_metadata_block_outcome("present_damage_region_clip_v1", true);
        assert!(out.contains("present_hdr_static_metadata"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_HDR_STATIC_METADATA_BLOCK");
    }
}
