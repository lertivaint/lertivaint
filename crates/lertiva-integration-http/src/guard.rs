//! Staging hardening for integration HTTP APIs.

use std::env;

const DEFAULT_MAX_URL: usize = 4096;
const DEFAULT_MAX_PARAM: usize = 256;

pub fn max_url_bytes() -> usize {
    env::var("LERTIVAINT_MOCK_SERVER_MAX_URL")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_MAX_URL)
}

fn bearer_token() -> Option<String> {
    env::var("LERTIVAINT_MOCK_SERVER_TOKEN")
        .ok()
        .filter(|t| !t.is_empty())
        .or_else(|| {
            env::var("LERTIVAINT_INTEGRATION_SERVER_TOKEN")
                .ok()
                .filter(|t| !t.is_empty())
        })
}

/// `/health` is public; `/v1/*` requires Bearer when token env is set.
pub fn authorize(path: &str, auth_header: Option<&str>) -> Option<(u16, String)> {
    if path == "/health" {
        return None;
    }
    if let Some(expected) = bearer_token() {
        let authorized =
            auth_header.is_some_and(|h| h.strip_prefix("Bearer ").is_some_and(|t| t == expected));
        if authorized {
            None
        } else {
            Some((401, r#"{"error":"unauthorized"}"#.into()))
        }
    } else {
        None
    }
}

pub fn url_allowed(url: &str) -> bool {
    url.len() <= max_url_bytes()
}

pub const TENANT_HEADER: &str = "X-Lertiva-Tenant";

pub fn tenant_required() -> bool {
    env::var("LERTIVAINT_TENANT_REQUIRED")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// C6 — optional multi-tenant header when `LERTIVAINT_TENANT_REQUIRED=1`.
pub fn tenant_authorized(tenant_header: Option<&str>) -> bool {
    if !tenant_required() {
        return true;
    }
    tenant_header.is_some_and(|t| !t.trim().is_empty())
}

pub fn safe_query_value(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= DEFAULT_MAX_PARAM
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn bearer_optional_when_token_unset() {
        let _g = ENV_LOCK.lock().expect("env lock");
        env::remove_var("LERTIVAINT_MOCK_SERVER_TOKEN");
        env::remove_var("LERTIVAINT_INTEGRATION_SERVER_TOKEN");
        assert!(authorize("/v1/graph", None).is_none());
    }

    #[test]
    fn bearer_required_when_token_set() {
        let _g = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_MOCK_SERVER_TOKEN", "staging-secret");
        assert_eq!(authorize("/v1/graph", None).map(|(c, _)| c), Some(401));
        assert!(authorize("/v1/graph", Some("Bearer staging-secret")).is_none());
        assert!(authorize("/health", None).is_none());
        env::remove_var("LERTIVAINT_MOCK_SERVER_TOKEN");
    }

    #[test]
    fn integration_server_token_alias() {
        let _g = ENV_LOCK.lock().expect("env lock");
        env::remove_var("LERTIVAINT_MOCK_SERVER_TOKEN");
        env::set_var("LERTIVAINT_INTEGRATION_SERVER_TOKEN", "prod-secret");
        assert!(authorize("/v1/doc", Some("Bearer prod-secret")).is_none());
        env::remove_var("LERTIVAINT_INTEGRATION_SERVER_TOKEN");
    }

    #[test]
    fn c6_tenant_header_required_when_enabled() {
        let _g = ENV_LOCK.lock().expect("env lock");
        env::remove_var("LERTIVAINT_TENANT_REQUIRED");
        assert!(tenant_authorized(None));
        env::set_var("LERTIVAINT_TENANT_REQUIRED", "1");
        assert!(!tenant_authorized(None));
        assert!(tenant_authorized(Some("acme")));
        env::remove_var("LERTIVAINT_TENANT_REQUIRED");
    }

    /// B6 — test kullanıcı auth (401 vs Bearer OK).
    #[test]
    fn b6_product_auth_test_user() {
        let _g = ENV_LOCK.lock().expect("env lock");
        env::set_var("LERTIVAINT_MOCK_SERVER_TOKEN", "b6-test-user");
        assert_eq!(
            authorize("/v1/graph", Some("Bearer wrong")).map(|(c, _)| c),
            Some(401)
        );
        assert!(authorize("/v1/graph", Some("Bearer b6-test-user")).is_none());
        env::remove_var("LERTIVAINT_MOCK_SERVER_TOKEN");
    }
}
