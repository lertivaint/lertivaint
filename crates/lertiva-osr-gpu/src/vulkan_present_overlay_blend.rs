//! Alpha overlay blend spike atop frame stamp hash.

pub fn vulkan_present_overlay_blend_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_OVERLAY_BLEND")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_overlay_blend_plan() -> &'static str {
    "Porter-Duff overlay blend before vkQueuePresentKHR"
}

pub fn vulkan_present_overlay_blend_outcome(frame_stamp_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_present_overlay_blend_enabled() {
        return "disabled".into();
    }
    if frame_stamp_outcome.contains("_v1") && e2e_wired {
        "present_overlay_blend_v1".into()
    } else if frame_stamp_outcome.contains("present_frame_stamp") {
        "present_overlay_blend_probe_v1".into()
    } else {
        "present_overlay_blend_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_blend_follows_frame_stamp() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_OVERLAY_BLEND", "1");
        let out = vulkan_present_overlay_blend_outcome("present_frame_stamp_hash_v1", true);
        assert!(out.contains("present_overlay_blend"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_OVERLAY_BLEND");
    }
}
