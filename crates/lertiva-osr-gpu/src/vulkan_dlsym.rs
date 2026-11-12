//! Linux `dlsym` probe spike for `vkQueuePresentKHR`.

pub fn vulkan_dlsym_present_khr_enabled() -> bool {
    std::env::var("LERTIVAINT_VULKAN_DLSYM_PRESENT_KHR")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn vulkan_dlsym_present_khr_symbol() -> &'static str {
    "vkQueuePresentKHR"
}

/// Probe dynamic symbol resolution (Linux only; spike).
pub fn vulkan_dlsym_present_khr_probe() -> String {
    if !vulkan_dlsym_present_khr_enabled() {
        return "disabled".into();
    }
    probe_platform()
}

#[cfg(target_os = "linux")]
fn probe_platform() -> String {
    use std::ffi::CString;
    // SAFETY: dlopen/dlsym/dlclose on libvulkan — spike only, no call through pointer.
    unsafe {
        let lib = CString::new("libvulkan.so.1").expect("lib name");
        let handle = libc::dlopen(lib.as_ptr(), libc::RTLD_LAZY);
        if handle.is_null() {
            return "dlopen_libvulkan_failed".into();
        }
        let sym_name = CString::new(vulkan_dlsym_present_khr_symbol()).expect("symbol");
        let sym = libc::dlsym(handle, sym_name.as_ptr());
        libc::dlclose(handle);
        if sym.is_null() {
            "dlsym_vkQueuePresentKHR_missing".into()
        } else {
            "dlsym_vkQueuePresentKHR_resolved_v1".into()
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn probe_platform() -> String {
    "dlsym_vkQueuePresentKHR_skip_non_linux".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_reports_disabled_without_env() {
        std::env::remove_var("LERTIVAINT_VULKAN_DLSYM_PRESENT_KHR");
        assert_eq!(vulkan_dlsym_present_khr_probe(), "disabled");
    }
}
