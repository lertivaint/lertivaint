//! AWS SigV4 presigned GET URL spike for S3-compatible object store.

use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

pub fn sigv4_presign_enabled() -> bool {
    std::env::var("LERTIVAINT_OBJECT_STORE_SIGV4")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

fn sha256_hex(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = HmacSha256::new_from_slice(key).expect("hmac key");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

fn signing_key(secret: &str, date_stamp: &str, region: &str, service: &str) -> Vec<u8> {
    let k_date = hmac_sha256(format!("AWS4{secret}").as_bytes(), date_stamp.as_bytes());
    let k_region = hmac_sha256(&k_date, region.as_bytes());
    let k_service = hmac_sha256(&k_region, service.as_bytes());
    hmac_sha256(&k_service, b"aws4_request")
}

fn amz_date_and_stamp() -> (String, String) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let datetime = chrono_like_utc(secs);
    let date_stamp = datetime.chars().take(8).collect::<String>();
    (datetime, date_stamp)
}

fn chrono_like_utc(secs: u64) -> String {
    // Minimal UTC `YYYYMMDDTHHMMSSZ` without chrono crate.
    let days = secs / 86_400;
    let mut y = 1970i64;
    let mut rem = days as i64;
    loop {
        let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
        let year_days = if leap { 366 } else { 365 };
        if rem < year_days {
            break;
        }
        rem -= year_days;
        y += 1;
    }
    let month_days = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let mut m = 0usize;
    while m < 12 {
        let mut md = month_days[m];
        if m == 1 && leap {
            md += 1;
        }
        if rem < md {
            break;
        }
        rem -= md;
        m += 1;
    }
    let day = rem + 1;
    let tod = secs % 86_400;
    let hour = tod / 3600;
    let min = (tod % 3600) / 60;
    let sec = tod % 60;
    format!(
        "{y:04}{mon:02}{day:02}T{hour:02}{min:02}{sec:02}Z",
        y = y as u32,
        mon = m + 1,
        day = day as u32,
        hour = hour,
        min = min,
        sec = sec
    )
}

/// Path-style presigned GET: `{endpoint}/{bucket}/{key}` with SigV4 query params.
#[allow(clippy::too_many_arguments)]
pub fn presign_get_path_style(
    endpoint: &str,
    bucket: &str,
    key: &str,
    access_key: &str,
    secret_key: &str,
    region: &str,
    expires_secs: u64,
    session_token: Option<&str>,
) -> Result<String, String> {
    let key = key.trim_start_matches('/');
    let canonical_uri = format!("/{bucket}/{key}");
    let host = endpoint
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_end_matches('/');
    let (amz_date, date_stamp) = amz_date_and_stamp();
    let credential_scope = format!("{date_stamp}/{region}/s3/aws4_request");
    let credential = format!("{access_key}/{credential_scope}");
    let expires_string = expires_secs.to_string();
    let signed_headers = "host";
    let mut query_params: Vec<(&str, &str)> = vec![
        ("X-Amz-Algorithm", "AWS4-HMAC-SHA256"),
        ("X-Amz-Credential", credential.as_str()),
        ("X-Amz-Date", amz_date.as_str()),
        ("X-Amz-Expires", expires_string.as_str()),
        ("X-Amz-SignedHeaders", signed_headers),
    ];
    let session_token_holder;
    if let Some(token) = session_token.filter(|t| !t.is_empty()) {
        session_token_holder = token.to_string();
        query_params.push(("X-Amz-Security-Token", session_token_holder.as_str()));
    }
    let canonical_query = query_params
        .iter()
        .map(|(k, v)| format!("{}={}", url_encode(k), url_encode(v)))
        .collect::<Vec<_>>()
        .join("&");
    let canonical_headers = format!("host:{host}\n");
    let canonical_request = format!(
        "GET\n{canonical_uri}\n{canonical_query}\n{canonical_headers}\nhost\n UNSIGNED-PAYLOAD"
    );
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{credential_scope}\n{}",
        sha256_hex(canonical_request.as_bytes())
    );
    let key = signing_key(secret_key, &date_stamp, region, "s3");
    let signature: String = hmac_sha256(&key, string_to_sign.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let scheme = if endpoint.starts_with("http://") {
        "http"
    } else {
        "https"
    };
    Ok(format!(
        "{scheme}://{host}{canonical_uri}?{canonical_query}&X-Amz-Signature={signature}"
    ))
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn resolve_sigv4_credentials() -> Result<(String, String, Option<String>), String> {
    if let Some(sts) = crate::object_store_sts::resolve_sts_session()? {
        return Ok((
            sts.access_key_id,
            sts.secret_access_key,
            Some(sts.session_token),
        ));
    }
    let access_key = std::env::var("LERTIVAINT_S3_ACCESS_KEY_ID")
        .map_err(|_| "LERTIVAINT_S3_ACCESS_KEY_ID required for SigV4".to_string())?;
    let secret_key = std::env::var("LERTIVAINT_S3_SECRET_ACCESS_KEY")
        .map_err(|_| "LERTIVAINT_S3_SECRET_ACCESS_KEY required for SigV4".to_string())?;
    let token = std::env::var("LERTIVAINT_S3_SESSION_TOKEN")
        .ok()
        .filter(|t| !t.is_empty());
    Ok((access_key, secret_key, token))
}

pub fn presign_get_for_key(key: &str) -> Result<String, String> {
    crate::object_store_presign_iam::validate_presign_key(key)?;
    if !crate::object_store::s3_compat_enabled() {
        return Err("SigV4 presign requires LERTIVAINT_OBJECT_STORE_S3_COMPAT".into());
    }
    let (access_key, secret_key, session_token) = resolve_sigv4_credentials()?;
    let region = std::env::var("LERTIVAINT_S3_REGION").unwrap_or_else(|_| "us-east-1".into());
    let expires = std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN_EXPIRES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(900);
    let base = crate::object_store::resolve_object_store_base()?;
    let bucket = std::env::var("LERTIVAINT_OBJECT_STORE_URL")
        .ok()
        .and_then(|u| {
            u.strip_prefix("s3://")
                .map(|b| b.trim_end_matches('/').to_string())
        })
        .or_else(|| {
            base.rsplit('/')
                .next()
                .map(String::from)
                .filter(|s| !s.is_empty())
        })
        .ok_or_else(|| "could not resolve bucket for SigV4".to_string())?;
    let endpoint = std::env::var("LERTIVAINT_S3_ENDPOINT")
        .map_err(|_| "LERTIVAINT_S3_ENDPOINT required for SigV4".to_string())?;
    let url = presign_get_path_style(
        &endpoint,
        &bucket,
        key,
        &access_key,
        &secret_key,
        &region,
        expires,
        session_token.as_deref(),
    )?;
    lertiva_core::osr_e2e_metrics::record_sigv4_presign_e2e(key);
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presign_url_contains_signature() {
        let url = presign_get_path_style(
            "http://127.0.0.1:9000",
            "lertivaint",
            "arc/graph.json",
            "AKIA_TEST",
            "secret",
            "us-east-1",
            900,
            None,
        )
        .expect("presign");
        assert!(url.contains("X-Amz-Signature="));
        assert!(url.contains("arc/graph.json"));
    }
}
