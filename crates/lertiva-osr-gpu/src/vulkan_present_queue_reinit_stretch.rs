//! Present queue reinit stretch spike atop reset stretch.

pub fn vulkan_present_queue_reinit_stretch_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_reinit_stretch_plan() -> &'static str {
    "VkQueue reinit stretch after present queue reset stretch"
}

pub fn vulkan_present_queue_reinit_stretch_outcome(
    queue_reset_stretch_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_reinit_stretch_enabled() {
        return "disabled".into();
    }
    if queue_reset_stretch_outcome.contains("_v1") && e2e_wired {
        "present_queue_reinit_stretch_v1".into()
    } else if queue_reset_stretch_outcome.contains("present_queue_reset_stretch") {
        "present_queue_reinit_stretch_probe_v1".into()
    } else {
        "present_queue_reinit_stretch_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_reinit_stretch_follows_reset() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_STRETCH", "1");
        let out =
            vulkan_present_queue_reinit_stretch_outcome("present_queue_reset_stretch_v1", true);
        assert!(out.contains("present_queue_reinit_stretch"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_STRETCH");
    }
}
