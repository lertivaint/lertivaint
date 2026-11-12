//! STS session credentials for production presign (JSON file spike).

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct StsSession {
    pub access_key_id: String,
    pub secret_access_key: String,
    pub session_token: String,
}

pub fn sts_presign_enabled() -> bool {
    std::env::var("LERTIVAINT_OBJECT_STORE_STS")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn production_iam_strict_enabled() -> bool {
    std::env::var("LERTIVAINT_OBJECT_STORE_IAM_POLICY_STRICT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// `LERTIVAINT_STS_SESSION_JSON` — path to JSON credentials from AssumeRole.
pub fn resolve_sts_session() -> Result<Option<StsSession>, String> {
    if !sts_presign_enabled() {
        return Ok(None);
    }
    if production_iam_strict_enabled() && !crate::object_store_presign_iam::presign_iam_enabled() {
        return Err("IAM policy strict requires LERTIVAINT_OBJECT_STORE_PRESIGN_IAM".into());
    }
    if crate::object_store_sts_assume::assume_role_automation_enabled() {
        return crate::object_store_sts_assume::resolve_assume_role_session().map(Some);
    }
    let path = std::env::var("LERTIVAINT_STS_SESSION_JSON")
        .map_err(|_| "LERTIVAINT_STS_SESSION_JSON required when STS presign enabled".to_string())?;
    let raw = std::fs::read_to_string(&path).map_err(|e| format!("read sts session json: {e}"))?;
    let session: StsSession =
        serde_json::from_str(&raw).map_err(|e| format!("parse sts session json: {e}"))?;
    if session.access_key_id.len() < 8 || session.secret_access_key.len() < 8 {
        return Err("STS session credentials too short".into());
    }
    if session.session_token.is_empty() {
        return Err("STS session_token empty".into());
    }
    Ok(Some(session))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn loads_sts_session_from_json_file() {
        let _g = ENV_LOCK.lock().expect("env lock");
        let path = std::env::temp_dir().join(format!("lertivaint-sts-{}.json", std::process::id()));
        fs::write(
            &path,
            r#"{"access_key_id":"AKIA_STSKEY","secret_access_key":"stssecret","session_token":"tok"}"#,
        )
        .expect("write");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_STS", "1");
        std::env::set_var(
            "LERTIVAINT_STS_SESSION_JSON",
            path.to_string_lossy().to_string(),
        );
        let session = resolve_sts_session().expect("resolve");
        assert!(session.is_some());
        let s = session.unwrap();
        assert_eq!(s.session_token, "tok");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_STS");
        std::env::remove_var("LERTIVAINT_STS_SESSION_JSON");
        let _ = fs::remove_file(path);
    }
}
