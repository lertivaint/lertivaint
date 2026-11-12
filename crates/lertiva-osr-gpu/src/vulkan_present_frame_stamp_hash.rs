//! Per-frame stamp hash spike atop metadata embed tag.

pub fn vulkan_present_frame_stamp_hash_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_FRAME_STAMP_HASH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_frame_stamp_hash_plan() -> &'static str {
    "SHA-256 frame stamp before vkQueuePresentKHR"
}

pub fn vulkan_present_frame_stamp_hash_outcome(metadata_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_frame_stamp_hash_enabled() {
        return "disabled".into();
    }
    if metadata_outcome.contains("_v1") && e2e_wired {
        "present_frame_stamp_hash_v1".into()
    } else if metadata_outcome.contains("present_metadata") {
        "present_frame_stamp_probe_v1".into()
    } else {
        "present_frame_stamp_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_stamp_follows_metadata() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_FRAME_STAMP_HASH", "1");
        let out = vulkan_present_frame_stamp_hash_outcome("present_metadata_embed_tag_v1", true);
        assert!(out.contains("present_frame_stamp"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_FRAME_STAMP_HASH");
    }
}
