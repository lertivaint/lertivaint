//! Presign IAM policy spike — prefix allow-list + credential shape checks.

pub fn presign_iam_enabled() -> bool {
    std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN_IAM")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

fn credentials_ok() -> Result<(), String> {
    let access = std::env::var("LERTIVAINT_S3_ACCESS_KEY_ID")
        .map_err(|_| "LERTIVAINT_S3_ACCESS_KEY_ID missing".to_string())?;
    let secret = std::env::var("LERTIVAINT_S3_SECRET_ACCESS_KEY")
        .map_err(|_| "LERTIVAINT_S3_SECRET_ACCESS_KEY missing".to_string())?;
    if access.len() < 8 {
        return Err("access key too short for IAM policy".into());
    }
    if secret.len() < 8 {
        return Err("secret key too short for IAM policy".into());
    }
    Ok(())
}

/// Comma-separated prefixes in `LERTIVAINT_OBJECT_STORE_PRESIGN_ALLOW_PREFIX`.
pub fn validate_presign_key(key: &str) -> Result<(), String> {
    if crate::object_store_sts::production_iam_strict_enabled() {
        if !crate::object_store_sts::sts_presign_enabled() {
            return Err("IAM policy strict requires LERTIVAINT_OBJECT_STORE_STS".into());
        }
        if !presign_iam_enabled() {
            return Err("IAM policy strict requires LERTIVAINT_OBJECT_STORE_PRESIGN_IAM".into());
        }
    }
    if !presign_iam_enabled() {
        return Ok(());
    }
    credentials_ok()?;
    let key = key.trim_start_matches('/');
    if let Ok(raw) = std::env::var("LERTIVAINT_OBJECT_STORE_PRESIGN_ALLOW_PREFIX") {
        let allowed: Vec<&str> = raw
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        if allowed.is_empty() {
            return Err("IAM enabled but allow prefix list empty".into());
        }
        if !allowed.iter().any(|p| key.starts_with(p)) {
            return Err(format!("presign denied for key (IAM prefix): {key}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn iam_denies_outside_prefix() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_IAM", "1");
        std::env::set_var("LERTIVAINT_S3_ACCESS_KEY_ID", "AKIA_TESTKEY");
        std::env::set_var("LERTIVAINT_S3_SECRET_ACCESS_KEY", "secretsecret");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN_ALLOW_PREFIX", "arc/,demo/");
        assert!(validate_presign_key("arc/graph.json").is_ok());
        assert!(validate_presign_key("private/secret").is_err());
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_IAM");
        std::env::remove_var("LERTIVAINT_S3_ACCESS_KEY_ID");
        std::env::remove_var("LERTIVAINT_S3_SECRET_ACCESS_KEY");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_ALLOW_PREFIX");
    }
}
