//! Production deploy renderer profile (`LERTIVAINT_DEPLOY_RENDERER_PROFILE`).

#[derive(Debug, Clone, serde::Serialize)]
pub struct DeployRendererProfileStatus {
    pub profile: String,
    pub catalog_match: bool,
    pub source: &'static str,
    pub deploy_env: Option<String>,
}

const ENV_PROFILE_MAP: &[(&str, &str)] = &[("production", "osr-e2e"), ("staging", "store-sigv4")];

pub fn deploy_env_name() -> Option<String> {
    std::env::var("LERTIVAINT_DEPLOY_ENV")
        .ok()
        .filter(|s| !s.is_empty())
}

pub fn deploy_profile_for_environment(env_name: &str) -> Option<&'static str> {
    ENV_PROFILE_MAP
        .iter()
        .find(|(name, _)| *name == env_name)
        .map(|(_, profile)| *profile)
}

pub fn deploy_renderer_profile_from_env() -> String {
    if let Ok(v) = std::env::var("LERTIVAINT_DEPLOY_RENDERER_PROFILE") {
        if !v.is_empty() {
            return v;
        }
    }
    if let Ok(secret) = std::env::var("LERTIVAINT_DEPLOY_RENDERER_PROFILE_SECRET") {
        if !secret.is_empty() {
            return secret;
        }
    }
    if let Some(env) = deploy_env_name() {
        if let Some(p) = deploy_profile_for_environment(&env) {
            return p.to_string();
        }
    }
    std::env::var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE").unwrap_or_default()
}

pub fn deploy_renderer_profile_status() -> DeployRendererProfileStatus {
    let from_deploy = std::env::var("LERTIVAINT_DEPLOY_RENDERER_PROFILE")
        .ok()
        .filter(|s| !s.is_empty());
    let from_secret = std::env::var("LERTIVAINT_DEPLOY_RENDERER_PROFILE_SECRET")
        .ok()
        .filter(|s| !s.is_empty());
    let deploy_env = deploy_env_name();
    let profile = from_deploy
        .clone()
        .or(from_secret.clone())
        .or_else(|| {
            deploy_env
                .as_deref()
                .and_then(deploy_profile_for_environment)
                .map(str::to_string)
        })
        .or_else(|| std::env::var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE").ok())
        .unwrap_or_default();
    let source = if from_deploy.is_some() {
        "deploy"
    } else if from_secret.is_some() {
        "secret"
    } else if deploy_env
        .as_deref()
        .and_then(deploy_profile_for_environment)
        .is_some()
    {
        "deploy_env"
    } else if std::env::var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE")
        .map(|s| !s.is_empty())
        .unwrap_or(false)
    {
        "production_renderer"
    } else {
        "unset"
    };
    let catalog_match = crate::renderer_env::production_renderer_profile_catalog()
        .iter()
        .any(|(id, _)| *id == profile.as_str());
    DeployRendererProfileStatus {
        profile,
        catalog_match,
        source,
        deploy_env,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deploy_profile_resolves_environment_default() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::remove_var("LERTIVAINT_DEPLOY_RENDERER_PROFILE");
        std::env::remove_var("LERTIVAINT_DEPLOY_RENDERER_PROFILE_SECRET");
        std::env::set_var("LERTIVAINT_DEPLOY_ENV", "staging");
        assert_eq!(deploy_renderer_profile_from_env(), "store-sigv4");
        std::env::remove_var("LERTIVAINT_DEPLOY_ENV");
    }

    #[test]
    fn deploy_profile_prefers_deploy_env() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_DEPLOY_RENDERER_PROFILE", "osr-e2e");
        std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE", "store-sigv4");
        assert_eq!(deploy_renderer_profile_from_env(), "osr-e2e");
        let st = deploy_renderer_profile_status();
        assert_eq!(st.source, "deploy");
        std::env::remove_var("LERTIVAINT_DEPLOY_RENDERER_PROFILE");
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE");
    }
}
