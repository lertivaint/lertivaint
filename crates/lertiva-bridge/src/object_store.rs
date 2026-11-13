//! Remote object store GET with optional S3 path-style compat + etag cache.

use std::collections::HashMap;
use std::io::Read;
use std::sync::Mutex;

static ETAG_CACHE: Mutex<Option<HashMap<String, CachedObject>>> = Mutex::new(None);

#[derive(Clone)]
struct CachedObject {
    etag: String,
    body: Vec<u8>,
}

pub fn s3_compat_enabled() -> bool {
    std::env::var("LERTIVAINT_OBJECT_STORE_S3_COMPAT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn presign_enabled() -> bool {
    std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// `LERTIVAINT_OBJECT_STORE_PRESIGN_TEMPLATE` with `{key}` → presigned GET URL (spike).
pub fn resolve_object_get_url(key: &str) -> Result<String, String> {
    if crate::object_store_sigv4::sigv4_presign_enabled() {
        return crate::object_store_sigv4::presign_get_for_key(key);
    }
    if presign_enabled() {
        let tpl = std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN_TEMPLATE").map_err(|_| {
            "LERTIVAINT_OBJECT_STORE_PRESIGN_TEMPLATE required when presign enabled".to_string()
        })?;
        if !tpl.contains("{key}") {
            return Err("presign template must contain {key}".into());
        }
        let key = key.trim_start_matches('/');
        return Ok(tpl.replace("{key}", key));
    }
    object_url(key)
}

/// Resolve `LERTIVAINT_OBJECT_STORE_URL` (supports `s3://bucket` + `LERTIVAINT_S3_ENDPOINT`).
pub fn resolve_object_store_base() -> Result<String, String> {
    let base = std::env::var("LERTIVAINT_OBJECT_STORE_URL")
        .map_err(|_| "LERTIVAINT_OBJECT_STORE_URL not set".to_string())?;
    if base.is_empty() {
        return Err("LERTIVAINT_OBJECT_STORE_URL empty".into());
    }
    if s3_compat_enabled() {
        if let Some(rest) = base.strip_prefix("s3://") {
            let bucket = rest.trim_end_matches('/');
            let endpoint = std::env::var("LERTIVAINT_S3_ENDPOINT")
                .map_err(|_| "LERTIVAINT_S3_ENDPOINT required when base is s3://".to_string())?;
            return Ok(format!("{}/{}", endpoint.trim_end_matches('/'), bucket));
        }
    }
    Ok(base.trim_end_matches('/').to_string())
}

pub fn object_url(key: &str) -> Result<String, String> {
    let base = resolve_object_store_base()?;
    Ok(format!("{}/{}", base, key.trim_start_matches('/')))
}

fn cache() -> std::sync::MutexGuard<'static, Option<HashMap<String, CachedObject>>> {
    let mut guard = ETAG_CACHE.lock().expect("etag cache lock");
    if guard.is_none() {
        *guard = Some(HashMap::new());
    }
    guard
}

/// `GET {base}/{key}` with optional `If-None-Match` when etag cached.
pub fn object_store_get(key: &str) -> Result<Vec<u8>, String> {
    let retries = crate::object_store_presign_refresh::presign_retries_remaining_on_start();
    object_store_get_inner(key, retries, 0)
}

fn object_store_get_inner(
    key: &str,
    retries_remaining: u8,
    retry_index: u8,
) -> Result<Vec<u8>, String> {
    let url = resolve_object_get_url(key)?;
    let mut req = ureq::get(&url);
    if let Ok(token) = std::env::var("LERTIVAINT_SERVICE_TOKEN") {
        if !token.is_empty() {
            req = req.set("Authorization", &format!("Bearer {token}"));
        }
    }
    if std::env::var("LERTIVAINT_OBJECT_STORE_ETAG_CACHE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(true)
    {
        if let Some(cached) = cache().as_ref().and_then(|m| m.get(key)) {
            req = req.set("If-None-Match", &cached.etag);
        }
    }
    let response = req
        .call()
        .map_err(|e| format!("http request failed: {e}"))?;
    if response.status() == 304 {
        return cache()
            .as_ref()
            .and_then(|m| m.get(key))
            .map(|c| c.body.clone())
            .ok_or_else(|| "304 without cached body".into());
    }
    let status = response.status();
    if crate::object_store_presign_refresh::should_retry_after_status(status, retries_remaining) {
        crate::object_store_presign_refresh::invalidate_presign_credentials();
        crate::object_store_presign_refresh::sleep_presign_backoff(retry_index);
        return object_store_get_inner(
            key,
            retries_remaining.saturating_sub(1),
            retry_index.saturating_add(1),
        );
    }
    if status != 200 {
        return Err(format!("http status {status}"));
    }
    let etag = response.header("etag").map(|s| s.to_string());
    let mut body = Vec::new();
    response
        .into_reader()
        .read_to_end(&mut body)
        .map_err(|e| e.to_string())?;
    if let Some(etag) = etag {
        if let Some(map) = cache().as_mut() {
            map.insert(
                key.to_string(),
                CachedObject {
                    etag,
                    body: body.clone(),
                },
            );
        }
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s3_url_resolves_to_endpoint_bucket() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_S3_COMPAT", "1");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_URL", "s3://lertivaint");
        std::env::set_var("LERTIVAINT_S3_ENDPOINT", "http://127.0.0.1:9000");
        assert_eq!(
            resolve_object_store_base().expect("base"),
            "http://127.0.0.1:9000/lertivaint"
        );
        assert_eq!(
            object_url("arc/graph.json").expect("url"),
            "http://127.0.0.1:9000/lertivaint/arc/graph.json"
        );
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_S3_COMPAT");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_URL");
        std::env::remove_var("LERTIVAINT_S3_ENDPOINT");
    }

    #[test]
    fn presign_template_resolves_key() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_SIGV4");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_S3_COMPAT");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN", "1");
        std::env::set_var(
            "LERTIVAINT_OBJECT_STORE_PRESIGN_TEMPLATE",
            "https://signer.example/o/{key}?X-Amz-Signature=stub",
        );
        assert_eq!(
            resolve_object_get_url("arc/graph.json").expect("url"),
            "https://signer.example/o/arc/graph.json?X-Amz-Signature=stub"
        );
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_TEMPLATE");
    }
}
