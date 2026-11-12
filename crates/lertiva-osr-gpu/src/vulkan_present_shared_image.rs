//! `VK_KHR_shared_presentable_image` spike (after semaphore pool).

pub fn vulkan_present_shared_image_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_present_shared_image_plan() -> &'static str {
    "VK_KHR_shared_presentable_image → shared swapchain image index reuse"
}

pub fn vulkan_present_shared_image_outcome(
    semaphore_pool_outcome: &str,
    e2e_wired: bool,
) -> String {
    if !vulkan_present_shared_image_enabled() {
        return "disabled".into();
    }
    if semaphore_pool_outcome.contains("_v1") && e2e_wired {
        "present_shared_image_khr_v1".into()
    } else if semaphore_pool_outcome.contains("present_semaphore_pool") {
        "present_shared_image_probe_v1".into()
    } else {
        "present_shared_image_deferred_v0".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_image_follows_semaphore_pool() {
        std::env::set_var("LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE", "1");
        let out = vulkan_present_shared_image_outcome("present_semaphore_pool_ring_v1", true);
        assert!(out.contains("present_shared_image"));
        std::env::remove_var("LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE");
    }
}
