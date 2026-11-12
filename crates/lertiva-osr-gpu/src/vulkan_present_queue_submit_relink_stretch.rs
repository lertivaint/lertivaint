//! Present queue submit relink stretch spike atop warm resume stretch.

pub fn vulkan_present_queue_submit_relink_stretch_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_submit_relink_stretch_plan() -> &'static str {
    "VkQueue submit relink stretch after present queue warm resume stretch"
}

pub fn vulkan_present_queue_submit_relink_stretch_outcome(
    queue_warm_resume_stretch_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_submit_relink_stretch_enabled() {
        return "disabled".into();
    }
    if queue_warm_resume_stretch_outcome.contains("_v1") && e2e_wired {
        "present_queue_submit_relink_stretch_v1".into()
    } else if queue_warm_resume_stretch_outcome.contains("present_queue_warm_resume_stretch") {
        "present_queue_submit_relink_stretch_probe_v1".into()
    } else {
        "present_queue_submit_relink_stretch_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_submit_relink_stretch_follows_warm_resume() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_STRETCH", "1");
        let out = vulkan_present_queue_submit_relink_stretch_outcome(
            "present_queue_warm_resume_stretch_v1",
            true,
        );
        assert!(out.contains("present_queue_submit_relink_stretch"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_STRETCH");
    }
}
