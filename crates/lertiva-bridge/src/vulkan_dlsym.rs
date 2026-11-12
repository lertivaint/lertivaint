//! Vulkan `dlsym` present spike env (HTTP status without pulling in lertiva-osr-gpu).

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VulkanDlsymPresentStatus {
    pub enabled: bool,
    pub env_key: &'static str,
    pub symbol: &'static str,
    pub tauri_command: &'static str,
}

pub fn vulkan_dlsym_present_khr_env_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_DLSYM_PRESENT_KHR")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_dlsym_present_status() -> VulkanDlsymPresentStatus {
    VulkanDlsymPresentStatus {
        enabled: vulkan_dlsym_present_khr_env_enabled(),
        env_key: "LERTIVAINT_VULKAN_DLSYM_PRESENT_KHR",
        symbol: "vkQueuePresentKHR",
        tauri_command: "stage_osr_gpu_vk_dlsym_present_view",
    }
}
