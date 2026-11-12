//! SigV4-signed STS AssumeRole POST spike.

use super::object_store_sts::StsSession;
use super::object_store_sts_live::parse_sts_assume_role_xml;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

pub fn assume_role_sigv4_enabled() -> bool {
    std::env::var("LERTIVAINT_STS_SIGV4_ASSUME_ROLE")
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
    let amz_date = format!(
        "{y:04}{mon:02}{day:02}T{hour:02}{min:02}{sec:02}Z",
        y = y as u32,
        mon = m + 1,
        day = day as u32,
        hour = hour,
        min = min,
        sec = sec
    );
    let date_stamp = amz_date.chars().take(8).collect::<String>();
    (amz_date, date_stamp)
}

fn url_encode(value: &str) -> String {
    let mut out = String::new();
    for b in value.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Build Authorization header for STS AssumeRole POST (spike; no network in unit tests).
#[allow(clippy::too_many_arguments)]
pub fn sigv4_assume_role_authorization(
    host: &str,
    region: &str,
    amz_date: &str,
    date_stamp: &str,
    payload: &str,
    access_key: &str,
    secret_key: &str,
    session_token: Option<&str>,
) -> Result<String, String> {
    let payload_hash = sha256_hex(payload.as_bytes());
    let service = "sts";
    let credential_scope = format!("{date_stamp}/{region}/{service}/aws4_request");
    let signed_headers = if session_token.is_some() {
        "content-type;host;x-amz-date;x-amz-security-token"
    } else {
        "content-type;host;x-amz-date"
    };
    let token_header = session_token
        .filter(|t| !t.is_empty())
        .map(|t| format!("x-amz-security-token:{t}\n"))
        .unwrap_or_default();
    let canonical_headers = format!(
        "content-type:application/x-www-form-urlencoded; charset=utf-8\nhost:{host}\nx-amz-date:{amz_date}\n{token_header}"
    );
    let canonical_request =
        format!("POST\n/\n\n{canonical_headers}\n{signed_headers}\n{payload_hash}");
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{credential_scope}\n{}",
        sha256_hex(canonical_request.as_bytes())
    );
    let key = signing_key(secret_key, date_stamp, region, service);
    let signature: String = hmac_sha256(&key, string_to_sign.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let credential = format!("{access_key}/{credential_scope}");
    Ok(format!(
        "AWS4-HMAC-SHA256 Credential={credential}, SignedHeaders={signed_headers}, Signature={signature}"
    ))
}

pub fn fetch_assume_role_sigv4() -> Result<StsSession, String> {
    let role_arn = std::env::var("LERTIVAINT_STS_ASSUME_ROLE_ARN")
        .map_err(|_| "LERTIVAINT_STS_ASSUME_ROLE_ARN required".to_string())?;
    let endpoint = std::env::var("LERTIVAINT_STS_ENDPOINT")
        .unwrap_or_else(|_| "https://sts.amazonaws.com".into());
    let region = std::env::var("LERTIVAINT_S3_REGION").unwrap_or_else(|_| "us-east-1".into());
    let access_key = std::env::var("LERTIVAINT_S3_ACCESS_KEY_ID")
        .map_err(|_| "LERTIVAINT_S3_ACCESS_KEY_ID required for SigV4 AssumeRole".to_string())?;
    let secret_key = std::env::var("LERTIVAINT_S3_SECRET_ACCESS_KEY")
        .map_err(|_| "LERTIVAINT_S3_SECRET_ACCESS_KEY required for SigV4 AssumeRole".to_string())?;
    let session_token = std::env::var("LERTIVAINT_S3_SESSION_TOKEN")
        .ok()
        .filter(|t| !t.is_empty());
    let body = format!(
        "Action=AssumeRole&Version=2011-06-15&RoleArn={}&RoleSessionName=lertivaint",
        url_encode(&role_arn)
    );
    let host = endpoint
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_end_matches('/');
    let (amz_date, date_stamp) = amz_date_and_stamp();
    let auth = sigv4_assume_role_authorization(
        host,
        &region,
        &amz_date,
        &date_stamp,
        &body,
        &access_key,
        &secret_key,
        session_token.as_deref(),
    )?;
    let mut request = ureq::post(&endpoint)
        .set(
            "Content-Type",
            "application/x-www-form-urlencoded; charset=utf-8",
        )
        .set("Authorization", &auth)
        .set("x-amz-date", &amz_date);
    if let Some(token) = session_token.as_deref() {
        request = request.set("x-amz-security-token", token);
    }
    let response = request
        .send_string(&body)
        .map_err(|e| format!("STS SigV4 AssumeRole HTTP failed: {e}"))?;
    if response.status() != 200 {
        return Err(format!("STS SigV4 HTTP status {}", response.status()));
    }
    let text = response.into_string().map_err(|e| e.to_string())?;
    parse_sts_assume_role_xml(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_sigv4_assume_role_authorization() {
        let payload = "Action=AssumeRole&Version=2011-06-15&RoleArn=arn%3Aaws%3Aiam%3A%3A123%3Arole%2Fx&RoleSessionName=lertivaint";
        let (amz_date, date_stamp) = amz_date_and_stamp();
        let auth = sigv4_assume_role_authorization(
            "sts.amazonaws.com",
            "us-east-1",
            &amz_date,
            &date_stamp,
            payload,
            "AKIA_SIGV4",
            "secret",
            None,
        )
        .expect("auth");
        assert!(auth.starts_with("AWS4-HMAC-SHA256 Credential=AKIA_SIGV4/"));
        assert!(auth.contains("SignedHeaders=content-type;host;x-amz-date"));
        assert!(auth.contains("Signature="));
    }
}
