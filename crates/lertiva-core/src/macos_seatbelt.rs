//! macOS renderer seatbelt profile (UD5.1 — ürün yolu).

use crate::sandbox::sandbox_enforcement_effective;

pub const MACOS_RENDERER_SEATBELT_PROFILE: &str =
    include_str!("../../../docs/macos-renderer-seatbelt.sb");

/// `LERTIVAINT_MACOS_SEATBELT_RENDERER=1` + sandbox enforcement.
pub fn macos_seatbelt_renderer_requested() -> bool {
    if !sandbox_enforcement_effective() {
        return false;
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var("LERTIVAINT_MACOS_SEATBELT_RENDERER")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or_else(|_| {
                crate::sandbox::macos_embedded_cef_in_app()
                    && crate::sandbox::production_sandbox_preference_enabled()
            })
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

pub fn macos_seatbelt_renderer_product_ready() -> bool {
    MACOS_RENDERER_SEATBELT_PROFILE.contains("(version 1)")
        && MACOS_RENDERER_SEATBELT_PROFILE.contains("(deny default)")
}

#[cfg(target_os = "macos")]
mod imp {
    use std::ffi::CString;

    // libsandbox.dylib (`-lsandbox`), not an optional Sandbox.framework re-export on CI SDKs.
    #[link(name = "sandbox")]
    extern "C" {
        fn sandbox_init(
            profile: *const libc::c_char,
            flags: u64,
            errorbuf: *mut libc::c_char,
        ) -> libc::c_int;
    }

    const SANDBOX_NAMED: u64 = 1;

    pub fn apply_named_profile(profile: &str) -> Result<(), String> {
        let c_profile = CString::new(profile).map_err(|e| e.to_string())?;
        let mut err = [0i8; 1024];
        let rc = unsafe {
            sandbox_init(
                c_profile.as_ptr(),
                SANDBOX_NAMED,
                err.as_mut_ptr() as *mut libc::c_char,
            )
        };
        if rc == 0 {
            Ok(())
        } else {
            let msg = unsafe { std::ffi::CStr::from_ptr(err.as_ptr()) };
            Err(msg.to_string_lossy().into_owned())
        }
    }
}

/// Apply embedded renderer seatbelt when env + enforcement request it (macOS only).
pub fn try_apply_macos_renderer_seatbelt() -> Result<(), String> {
    if !macos_seatbelt_renderer_requested() {
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        imp::apply_named_profile(MACOS_RENDERER_SEATBELT_PROFILE)
    }
    #[cfg(not(target_os = "macos"))]
    {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ud51_seatbelt_profile_contract() {
        assert!(macos_seatbelt_renderer_product_ready());
    }
}
