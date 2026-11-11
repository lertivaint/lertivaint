//! Optional HTTP backends for production Zip/Arc/Page services.

/// `GET {base}/{path}` → response body (expects JSON).
pub fn service_get(env_var: &str, path: &str) -> Result<String, String> {
    let base = std::env::var(env_var).map_err(|_| format!("{env_var} not set"))?;
    if base.is_empty() {
        return Err(format!("{env_var} empty"));
    }
    let url = format!(
        "{}/{}",
        base.trim_end_matches('/'),
        path.trim_start_matches('/')
    );
    let mut req = ureq::get(&url);
    if let Ok(token) = std::env::var("LERTIVAINT_SERVICE_TOKEN") {
        if !token.is_empty() {
            req = req.set("Authorization", &format!("Bearer {token}"));
        }
    }
    let response = req
        .call()
        .map_err(|e| format!("http request failed: {e}"))?;
    if response.status() != 200 {
        return Err(format!("http status {}", response.status()));
    }
    response.into_string().map_err(|e| e.to_string())
}
