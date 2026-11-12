//! Live STS AssumeRole spike — LocalStack-compatible POST + XML parse.

use super::object_store_sts::StsSession;

pub fn assume_role_live_enabled() -> bool {
    std::env::var("LERTIVAINT_STS_ASSUME_ROLE_LIVE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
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

pub fn parse_sts_assume_role_xml(body: &str) -> Result<StsSession, String> {
    let access_key_id = extract_xml_tag(body, "AccessKeyId")
        .ok_or_else(|| "STS XML missing AccessKeyId".to_string())?;
    let secret_access_key = extract_xml_tag(body, "SecretAccessKey")
        .ok_or_else(|| "STS XML missing SecretAccessKey".to_string())?;
    let session_token = extract_xml_tag(body, "SessionToken")
        .ok_or_else(|| "STS XML missing SessionToken".to_string())?;
    Ok(StsSession {
        access_key_id,
        secret_access_key,
        session_token,
    })
}

fn extract_xml_tag(body: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = body.find(&open)? + open.len();
    let rest = body.get(start..)?;
    let end = rest.find(&close)?;
    Some(rest[..end].to_string())
}

/// POST AssumeRole to `LERTIVAINT_STS_ENDPOINT` (LocalStack / compatible).
pub fn fetch_assume_role_live() -> Result<StsSession, String> {
    if crate::object_store_sts_sigv4::assume_role_sigv4_enabled() {
        return crate::object_store_sts_sigv4::fetch_assume_role_sigv4();
    }
    let role_arn = std::env::var("LERTIVAINT_STS_ASSUME_ROLE_ARN")
        .map_err(|_| "LERTIVAINT_STS_ASSUME_ROLE_ARN required".to_string())?;
    let endpoint = std::env::var("LERTIVAINT_STS_ENDPOINT")
        .unwrap_or_else(|_| "https://sts.amazonaws.com".into());
    if endpoint.contains("amazonaws.com")
        && !endpoint.contains("localhost")
        && !endpoint.contains("127.0.0.1")
    {
        return Err(
            "live AssumeRole against AWS SigV4 endpoint not implemented; set LERTIVAINT_STS_ENDPOINT to LocalStack or LERTIVAINT_STS_SIGV4_ASSUME_ROLE=1".into(),
        );
    }
    let body = format!(
        "Action=AssumeRole&Version=2011-06-15&RoleArn={}&RoleSessionName=lertivaint",
        url_encode(&role_arn)
    );
    let response = ureq::post(&endpoint)
        .set("Content-Type", "application/x-www-form-urlencoded")
        .send_string(&body)
        .map_err(|e| format!("STS AssumeRole HTTP failed: {e}"))?;
    if response.status() != 200 {
        return Err(format!("STS HTTP status {}", response.status()));
    }
    let text = response.into_string().map_err(|e| e.to_string())?;
    parse_sts_assume_role_xml(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_assume_role_xml() {
        let xml = r#"<AssumeRoleResponse><AssumeRoleResult><Credentials>
<AccessKeyId>AKIA_LIVE</AccessKeyId>
<SecretAccessKey>secretlive</SecretAccessKey>
<SessionToken>live-tok</SessionToken>
</Credentials></AssumeRoleResult></AssumeRoleResponse>"#;
        let session = parse_sts_assume_role_xml(xml).expect("parse");
        assert_eq!(session.access_key_id, "AKIA_LIVE");
        assert_eq!(session.session_token, "live-tok");
    }
}
