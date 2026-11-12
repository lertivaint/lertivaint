//! Presign / SigV4 URL refresh on HTTP 403 (expired credentials spike).

pub fn presign_403_refresh_enabled() -> bool {
    std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN_403_REFRESH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn presign_refresh_active() -> bool {
    presign_403_refresh_enabled()
        && (crate::object_store_sigv4::sigv4_presign_enabled()
            || crate::object_store::presign_enabled())
}

pub fn invalidate_presign_credentials() {
    if crate::object_store_sts_refresh::sts_credential_refresh_enabled() {
        crate::object_store_sts_refresh::clear_sts_session_cache();
    }
}

pub fn should_retry_after_status(status: u16, allow_retry: bool) -> bool {
    status == 403 && presign_refresh_active() && allow_retry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_on_403_when_refresh_enabled() {
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_403_REFRESH", "1");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_SIGV4", "1");
        assert!(should_retry_after_status(403, true));
        assert!(!should_retry_after_status(403, false));
        assert!(!should_retry_after_status(404, true));
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_403_REFRESH");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_SIGV4");
    }
}
