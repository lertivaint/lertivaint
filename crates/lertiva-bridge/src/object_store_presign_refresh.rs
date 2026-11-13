//! Presign / SigV4 URL refresh on HTTP 403 (expired credentials spike).

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn presign_403_refresh_enabled() -> bool {
    std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN_403_REFRESH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn presign_backoff_enabled() -> bool {
    std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn presign_backoff_exponential_enabled() -> bool {
    std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_EXPONENTIAL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn presign_backoff_jitter_enabled() -> bool {
    std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_JITTER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn presign_jitter_random_enabled() -> bool {
    std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN_JITTER_RANDOM")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn presign_backoff_max_ms() -> Option<u64> {
    std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_MAX_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|&n| n > 0)
}

pub fn presign_jitter_cap_ms() -> u64 {
    std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN_JITTER_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| presign_backoff_ms() / 4)
}

pub fn presign_refresh_max_attempts() -> u8 {
    std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN_REFRESH_MAX")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3)
        .clamp(1, 8)
}

pub fn presign_backoff_ms() -> u64 {
    std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(100)
}

pub fn presign_jitter_ms_for_retry(retry_index: u8) -> u64 {
    if !presign_backoff_jitter_enabled() {
        return 0;
    }
    let cap = presign_jitter_cap_ms();
    if cap == 0 {
        return 0;
    }
    if presign_jitter_random_enabled() {
        let mut hasher = DefaultHasher::new();
        retry_index.hash(&mut hasher);
        if let Ok(d) = SystemTime::now().duration_since(UNIX_EPOCH) {
            d.as_nanos().hash(&mut hasher);
        }
        return hasher.finish() % cap.saturating_add(1);
    }
    (u64::from(retry_index).wrapping_mul(17).wrapping_add(3)) % cap.saturating_add(1)
}

pub fn presign_backoff_ms_for_retry(retry_index: u8) -> u64 {
    let base = presign_backoff_ms();
    let scaled = if presign_backoff_exponential_enabled() {
        let shift = retry_index.min(6);
        base.saturating_mul(1u64 << shift)
    } else {
        base
    };
    let with_jitter = scaled.saturating_add(presign_jitter_ms_for_retry(retry_index));
    match presign_backoff_max_ms() {
        Some(max) => with_jitter.min(max),
        None => with_jitter,
    }
}

pub fn presign_refresh_active() -> bool {
    presign_403_refresh_enabled()
        && (crate::object_store_sigv4::sigv4_presign_enabled()
            || crate::object_store::presign_enabled())
}

pub fn presign_retries_remaining_on_start() -> u8 {
    if !presign_refresh_active() {
        return 0;
    }
    presign_refresh_max_attempts().saturating_sub(1)
}

pub fn invalidate_presign_credentials() {
    if crate::object_store_unified_refresh::unified_refresh_active() {
        crate::object_store_unified_refresh::apply_unified_credential_refresh();
        return;
    }
    if crate::object_store_sts_refresh::sts_credential_refresh_enabled() {
        crate::object_store_sts_refresh::clear_sts_session_cache();
    }
}

pub fn should_retry_after_status(status: u16, retries_remaining: u8) -> bool {
    status == 403 && presign_refresh_active() && retries_remaining > 0
}

pub fn sleep_presign_backoff(retry_index: u8) {
    if presign_backoff_enabled() {
        thread::sleep(Duration::from_millis(presign_backoff_ms_for_retry(
            retry_index,
        )));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retry_on_403_when_refresh_enabled() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_403_REFRESH", "1");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_SIGV4", "1");
        assert!(should_retry_after_status(403, 2));
        assert!(!should_retry_after_status(403, 0));
        assert!(!should_retry_after_status(404, 2));
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_403_REFRESH");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_SIGV4");
    }

    #[test]
    fn max_attempts_clamped() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_REFRESH_MAX", "99");
        assert_eq!(presign_refresh_max_attempts(), 8);
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_403_REFRESH", "1");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_SIGV4", "1");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_REFRESH_MAX", "2");
        assert_eq!(presign_retries_remaining_on_start(), 1);
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_REFRESH_MAX");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_403_REFRESH");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_SIGV4");
    }

    #[test]
    fn exponential_backoff_doubles() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_MAX_MS");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_JITTER");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_MS", "50");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_EXPONENTIAL", "1");
        assert_eq!(presign_backoff_ms_for_retry(0), 50);
        assert_eq!(presign_backoff_ms_for_retry(1), 100);
        assert_eq!(presign_backoff_ms_for_retry(2), 200);
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_MS");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_EXPONENTIAL");
    }

    #[test]
    fn jitter_adds_to_backoff() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_MS", "100");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_JITTER", "1");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_JITTER_MS", "20");
        assert!(presign_backoff_ms_for_retry(0) >= 100);
        assert!(presign_backoff_ms_for_retry(0) <= 120);
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_MS");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_JITTER");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_JITTER_MS");
    }

    #[test]
    fn backoff_respects_max_cap() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_MS", "50");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_EXPONENTIAL", "1");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_MAX_MS", "120");
        assert_eq!(presign_backoff_ms_for_retry(5), 120);
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_MS");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_EXPONENTIAL");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_MAX_MS");
    }

    #[test]
    fn random_jitter_within_cap() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_JITTER", "1");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_JITTER_MS", "10");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_JITTER_RANDOM", "1");
        let j = presign_jitter_ms_for_retry(2);
        assert!(j <= 10);
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_JITTER");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_JITTER_MS");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_JITTER_RANDOM");
    }
}
