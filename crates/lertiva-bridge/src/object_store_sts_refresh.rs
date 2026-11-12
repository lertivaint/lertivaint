//! STS credential refresh spike — TTL cache before re-AssumeRole.

use super::object_store_sts::StsSession;
use std::sync::Mutex;
use std::time::{Duration, Instant};

struct CachedSession {
    session: StsSession,
    fetched_at: Instant,
}

static SESSION_CACHE: Mutex<Option<CachedSession>> = Mutex::new(None);
static REFRESH_COALESCE_MUTEX: Mutex<()> = Mutex::new(());

pub fn clear_sts_session_cache() {
    if let Ok(mut guard) = SESSION_CACHE.lock() {
        *guard = None;
    }
}

pub fn sts_credential_refresh_enabled() -> bool {
    std::env::var("LERTIVAINT_STS_CREDENTIAL_REFRESH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn sts_refresh_coalesce_enabled() -> bool {
    std::env::var("LERTIVAINT_STS_REFRESH_COALESCE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn sts_session_ttl_secs() -> u64 {
    std::env::var("LERTIVAINT_STS_SESSION_TTL_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3600)
}

pub fn session_expired(fetched_at: Instant, ttl: Duration) -> bool {
    fetched_at.elapsed() >= ttl
}

fn load_fresh_session() -> Result<StsSession, String> {
    crate::object_store_sts_assume::fetch_assume_role_session_no_cache()
}

/// Return cached STS session or refresh when TTL elapsed.
pub fn resolve_assume_role_session_cached() -> Result<StsSession, String> {
    if sts_refresh_coalesce_enabled() && sts_credential_refresh_enabled() {
        let _coalesce = REFRESH_COALESCE_MUTEX
            .lock()
            .map_err(|_| "sts refresh coalesce lock poisoned".to_string())?;
        return resolve_assume_role_session_cached_inner();
    }
    resolve_assume_role_session_cached_inner()
}

fn resolve_assume_role_session_cached_inner() -> Result<StsSession, String> {
    if !sts_credential_refresh_enabled() {
        return load_fresh_session();
    }
    let ttl = Duration::from_secs(sts_session_ttl_secs());
    let mut guard = SESSION_CACHE
        .lock()
        .map_err(|_| "sts session cache poisoned".to_string())?;
    if let Some(cached) = guard.as_ref() {
        if !session_expired(cached.fetched_at, ttl) {
            return Ok(cached.session.clone());
        }
    }
    let session = load_fresh_session()?;
    *guard = Some(CachedSession {
        session: session.clone(),
        fetched_at: Instant::now(),
    });
    Ok(session)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_expired_after_ttl() {
        let ttl = Duration::from_secs(1);
        let fetched = Instant::now() - Duration::from_secs(2);
        assert!(session_expired(fetched, ttl));
        let fresh = Instant::now();
        assert!(!session_expired(fresh, ttl));
    }

    #[test]
    fn cached_session_resolves_twice() {
        use crate::object_store_sts_assume::resolve_assume_role_session;
        use std::fs;
        use std::sync::Mutex;

        static ENV_LOCK: Mutex<()> = Mutex::new(());
        let _g = ENV_LOCK.lock().expect("env lock");
        *SESSION_CACHE.lock().expect("lock") = None;
        let path =
            std::env::temp_dir().join(format!("lertivaint-refresh-{}.json", std::process::id()));
        fs::write(
            &path,
            r#"{"role_arn":"arn:aws:iam::123:role/lertivaint","access_key_id":"AKIA_REFRESH","secret_access_key":"refSecret","session_token":"ref"}"#,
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
        std::env::set_var("LERTIVAINT_STS_SESSION_TTL_SECS", "3600");
        let a = resolve_assume_role_session().expect("first");
        let b = resolve_assume_role_session().expect("second");
        assert_eq!(a.session_token, b.session_token);
        std::env::remove_var("LERTIVAINT_STS_ASSUME_ROLE_ARN");
        std::env::remove_var("LERTIVAINT_STS_ASSUME_ROLE");
        std::env::remove_var("LERTIVAINT_STS_ASSUME_ROLE_MOCK_JSON");
        std::env::remove_var("LERTIVAINT_STS_CREDENTIAL_REFRESH");
        std::env::remove_var("LERTIVAINT_STS_SESSION_TTL_SECS");
        let _ = fs::remove_file(path);
        *SESSION_CACHE.lock().expect("lock") = None;
    }

    #[test]
    fn coalesce_serializes_concurrent_refresh() {
        use std::sync::Arc;
        use std::thread;

        static ENV_LOCK: Mutex<()> = Mutex::new(());
        let _g = ENV_LOCK.lock().expect("env lock");
        let path =
            std::env::temp_dir().join(format!("lertivaint-coalesce-{}.json", std::process::id()));
        std::fs::write(
            &path,
            r#"{"role_arn":"arn:aws:iam::123:role/lertivaint","access_key_id":"AKIA_COAL","secret_access_key":"coalSecret","session_token":"coal-tok"}"#,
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
        std::env::set_var("LERTIVAINT_STS_REFRESH_COALESCE", "1");
        std::env::set_var("LERTIVAINT_STS_SESSION_TTL_SECS", "0");
        *SESSION_CACHE.lock().expect("lock") = None;
        let path_arc = Arc::new(path.clone());
        let a = thread::spawn({
            let p = path_arc.clone();
            move || {
                std::env::set_var(
                    "LERTIVAINT_STS_ASSUME_ROLE_ARN",
                    "arn:aws:iam::123:role/lertivaint",
                );
                std::env::set_var("LERTIVAINT_STS_ASSUME_ROLE", "1");
                std::env::set_var("LERTIVAINT_STS_CREDENTIAL_REFRESH", "1");
                std::env::set_var("LERTIVAINT_STS_REFRESH_COALESCE", "1");
                std::env::set_var("LERTIVAINT_STS_SESSION_TTL_SECS", "0");
                std::env::set_var(
                    "LERTIVAINT_STS_ASSUME_ROLE_MOCK_JSON",
                    p.to_string_lossy().to_string(),
                );
                resolve_assume_role_session_cached()
            }
        });
        let b = thread::spawn({
            let p = path_arc;
            move || {
                std::env::set_var(
                    "LERTIVAINT_STS_ASSUME_ROLE_ARN",
                    "arn:aws:iam::123:role/lertivaint",
                );
                std::env::set_var("LERTIVAINT_STS_ASSUME_ROLE", "1");
                std::env::set_var("LERTIVAINT_STS_CREDENTIAL_REFRESH", "1");
                std::env::set_var("LERTIVAINT_STS_REFRESH_COALESCE", "1");
                std::env::set_var("LERTIVAINT_STS_SESSION_TTL_SECS", "0");
                std::env::set_var(
                    "LERTIVAINT_STS_ASSUME_ROLE_MOCK_JSON",
                    p.to_string_lossy().to_string(),
                );
                resolve_assume_role_session_cached()
            }
        });
        let tok_a = a.join().expect("join a").expect("session a").session_token;
        let tok_b = b.join().expect("join b").expect("session b").session_token;
        assert_eq!(tok_a, tok_b);
        assert_eq!(tok_a, "coal-tok");
        std::env::remove_var("LERTIVAINT_STS_ASSUME_ROLE_ARN");
        std::env::remove_var("LERTIVAINT_STS_ASSUME_ROLE");
        std::env::remove_var("LERTIVAINT_STS_ASSUME_ROLE_MOCK_JSON");
        std::env::remove_var("LERTIVAINT_STS_CREDENTIAL_REFRESH");
        std::env::remove_var("LERTIVAINT_STS_REFRESH_COALESCE");
        std::env::remove_var("LERTIVAINT_STS_SESSION_TTL_SECS");
        let _ = std::fs::remove_file(path);
        *SESSION_CACHE.lock().expect("lock") = None;
    }
}
