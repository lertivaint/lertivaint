//! Present queue refresh cadence stretch spike atop compositor yield stretch.

pub fn vulkan_present_queue_refresh_cadence_stretch_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_STRETCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_queue_refresh_cadence_stretch_plan() -> &'static str {
    "VkQueue refresh cadence stretch after compositor yield stretch (resubmit or gate path)"
}

pub fn vulkan_present_queue_refresh_cadence_stretch_outcome(
    queue_compositor_yield_stretch_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_queue_refresh_cadence_stretch_enabled() {
        return "disabled".into();
    }
    if queue_compositor_yield_stretch_outcome.contains("_v1") && e2e_wired {
        "present_queue_refresh_cadence_stretch_v1".into()
    } else if queue_compositor_yield_stretch_outcome
        .contains("present_queue_compositor_yield_stretch")
    {
        "present_queue_refresh_cadence_stretch_probe_v1".into()
    } else {
        "present_queue_refresh_cadence_stretch_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_refresh_cadence_stretch_follows_compositor_yield() {
        std::env::set_var(
            "LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_STRETCH",
            "1",
        );
        let out = vulkan_present_queue_refresh_cadence_stretch_outcome(
            "present_queue_compositor_yield_stretch_v1",
            true,
        );
        assert!(out.contains("present_queue_refresh_cadence_stretch"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_STRETCH");
    }
}
