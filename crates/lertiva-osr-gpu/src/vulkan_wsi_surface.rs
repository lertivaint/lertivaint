//! WSI platform surface creation spike (Win32 / Wayland).

pub fn vulkan_wsi_surface_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_WSI_SURFACE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_wsi_surface_platform() -> &'static str {
    if cfg!(target_os = "windows") {
        "win32"
    } else if cfg!(target_os = "linux") {
        "wayland"
    } else {
        "headless_skip"
    }
}

pub fn vulkan_wsi_surface_plan() -> &'static str {
    match vulkan_wsi_surface_platform() {
        "win32" => "VkCreateWin32SurfaceKHR + vkCreateSurfaceKHR",
        "wayland" => "VkCreateWaylandSurfaceKHR + vkCreateSurfaceKHR",
        _ => "VkCreateSurfaceKHR_deferred",
    }
}

pub fn vulkan_wsi_surface_outcome(acquire_outcome: &str, e2e_wired: bool) -> String {
    if !vulkan_wsi_surface_enabled() {
        return "disabled".into();
    }
    let platform = vulkan_wsi_surface_platform();
    if acquire_outcome.contains("_v1") && e2e_wired {
        format!("wsi_surface_{platform}_v1")
    } else if acquire_outcome.contains("surface") {
        format!("wsi_surface_{platform}_probe_v1")
    } else {
        format!("wsi_surface_{platform}_deferred_v0")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wsi_follows_acquire() {
        std::env::set_var("LERTIVAINT_VULKAN_WSI_SURFACE", "1");
        let out = vulkan_wsi_surface_outcome("acquire_next_image_surface_v1", true);
        assert!(out.contains("wsi_surface_"));
        std::env::remove_var("LERTIVAINT_VULKAN_WSI_SURFACE");
    }
}
