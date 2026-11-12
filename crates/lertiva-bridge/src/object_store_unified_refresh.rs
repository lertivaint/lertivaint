//! Unified presign + STS credential refresh on object-store 403.

use std::sync::Mutex;

static LAST_UNIFIED_REFRESH: Mutex<Option<String>> = Mutex::new(None);

pub fn unified_credential_refresh_enabled() -> bool {
    std::env::var("LERTIVAINT_OBJECT_STORE_UNIFIED_REFRESH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn unified_refresh_active() -> bool {
    unified_credential_refresh_enabled()
        && (crate::object_store_presign_refresh::presign_refresh_active()
            || crate::object_store_sts_refresh::sts_credential_refresh_enabled())
}

pub fn last_unified_refresh_status() -> Option<String> {
    LAST_UNIFIED_REFRESH.lock().ok()?.clone()
}

/// Invalidate cached credentials and optionally warm STS under coalesce.
pub fn apply_unified_credential_refresh() {
    crate::object_store_sts_refresh::clear_sts_session_cache();
    let sts = if crate::object_store_sts_refresh::sts_credential_refresh_enabled() {
        match crate::object_store_sts_refresh::resolve_assume_role_session_cached() {
            Ok(s) => format!("sts_session_warmed:{}", s.session_token.len()),
            Err(e) => format!("sts_warm_err:{e}"),
        }
    } else {
        "sts_refresh_disabled".into()
    };
    let presign: String = if crate::object_store_presign_refresh::presign_refresh_active() {
        "presign_credential_invalidate".into()
    } else {
        "presign_refresh_disabled".into()
    };
    if let Ok(mut g) = LAST_UNIFIED_REFRESH.lock() {
        *g = Some(format!("unified_refresh:{presign}:{sts}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::Mutex;

    #[test]
    fn unified_refresh_warms_sts_and_records_status() {
        static ENV_LOCK: Mutex<()> = Mutex::new(());
        let _g = ENV_LOCK.lock().expect("env lock");
        crate::object_store_sts_refresh::clear_sts_session_cache();
        let path =
            std::env::temp_dir().join(format!("lertivaint-unified-{}.json", std::process::id()));
        fs::write(
            &path,
            r#"{"role_arn":"arn:aws:iam::123:role/lertivaint","access_key_id":"AKIA_UNI","secret_access_key":"uniSecret","session_token":"uni-tok"}"#,
        )
        .expect("write");
        std::env::set_var(
            "LERTIVAINT_STS_ASSUME_ROLE_ARN",
            "arn:aws:iam::123:role/lertivaint",
        );
        std::env::set_var("LERTIVAINT_STS_ASSUME_ROLE", "1");
        std::env::set_var(
            "LERTIVAINT_STS_ASSUME_ROLE_MOCK_JSON",
            path.to_string_lossy().to_string(),
        );
        std::env::set_var("LERTIVAINT_STS_CREDENTIAL_REFRESH", "1");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_403_REFRESH", "1");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_SIGV4", "1");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_UNIFIED_REFRESH", "1");
        assert!(unified_refresh_active());
        apply_unified_credential_refresh();
        let status = last_unified_refresh_status().expect("status");
        assert!(status.contains("unified_refresh"));
        assert!(status.contains("presign_credential_invalidate"));
        std::env::remove_var("LERTIVAINT_STS_ASSUME_ROLE_ARN");
        std::env::remove_var("LERTIVAINT_STS_ASSUME_ROLE");
        std::env::remove_var("LERTIVAINT_STS_ASSUME_ROLE_MOCK_JSON");
        std::env::remove_var("LERTIVAINT_STS_CREDENTIAL_REFRESH");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_403_REFRESH");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_SIGV4");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_UNIFIED_REFRESH");
        let _ = fs::remove_file(path);
        crate::object_store_sts_refresh::clear_sts_session_cache();
        *LAST_UNIFIED_REFRESH.lock().expect("lock") = None;
    }
}
