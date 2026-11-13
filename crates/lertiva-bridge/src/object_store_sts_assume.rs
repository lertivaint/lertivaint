//! AssumeRole automation spike — mock JSON until live AWS STS call lands.

use super::object_store_sts::StsSession;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
struct AssumeRoleMockResponse {
    #[serde(default)]
    role_arn: Option<String>,
    #[serde(flatten)]
    session: StsSession,
}

pub fn assume_role_automation_enabled() -> bool {
    std::env::var("LERTIVAINT_STS_ASSUME_ROLE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Load credentials from `LERTIVAINT_STS_ASSUME_ROLE_MOCK_JSON` after ARN check.
pub fn resolve_assume_role_session() -> Result<StsSession, String> {
    if crate::object_store_sts_refresh::sts_credential_refresh_enabled() {
        return crate::object_store_sts_refresh::resolve_assume_role_session_cached();
    }
    fetch_assume_role_session_no_cache()
}

pub(crate) fn fetch_assume_role_session_no_cache() -> Result<StsSession, String> {
    if crate::object_store_sts_live::assume_role_live_enabled() {
        return crate::object_store_sts_live::fetch_assume_role_live();
    }
    let role_arn = std::env::var("LERTIVAINT_STS_ASSUME_ROLE_ARN")
        .map_err(|_| "LERTIVAINT_STS_ASSUME_ROLE_ARN required".to_string())?;
    let path = std::env::var("LERTIVAINT_STS_ASSUME_ROLE_MOCK_JSON").map_err(|_| {
        "LERTIVAINT_STS_ASSUME_ROLE_MOCK_JSON required for AssumeRole automation spike".to_string()
    })?;
    let raw = std::fs::read_to_string(&path).map_err(|e| format!("read assume role mock: {e}"))?;
    let parsed: AssumeRoleMockResponse =
        serde_json::from_str(&raw).map_err(|e| format!("parse assume role mock: {e}"))?;
    if let Some(mock_arn) = parsed.role_arn.as_deref() {
        if mock_arn != role_arn {
            return Err("assume role mock ARN mismatch".into());
        }
    }
    if parsed.session.session_token.is_empty() {
        return Err("assume role session_token empty".into());
    }
    Ok(parsed.session)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn assume_role_mock_loads_session() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        crate::object_store_sts_refresh::clear_sts_session_cache();
        let path =
            std::env::temp_dir().join(format!("lertivaint-assume-{}.json", std::process::id()));
        fs::write(
            &path,
            r#"{"role_arn":"arn:aws:iam::123:role/lertivaint","access_key_id":"AKIA_ASSUME","secret_access_key":"assumeSecret","session_token":"sess"}"#,
        )
        .expect("write");
        std::env::set_var(
            "LERTIVAINT_STS_ASSUME_ROLE_ARN",
            "arn:aws:iam::123:role/lertivaint",
        );
        std::env::set_var(
            "LERTIVAINT_STS_ASSUME_ROLE_MOCK_JSON",
            path.to_string_lossy().to_string(),
        );
        let session = resolve_assume_role_session().expect("assume");
        assert_eq!(session.session_token, "sess");
        std::env::remove_var("LERTIVAINT_STS_ASSUME_ROLE_ARN");
        std::env::remove_var("LERTIVAINT_STS_ASSUME_ROLE_MOCK_JSON");
        let _ = fs::remove_file(path);
    }
}
