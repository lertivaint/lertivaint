//! Production deploy renderer profile (`LERTIVAINT_DEPLOY_RENDERER_PROFILE`).

#[derive(Debug, Clone, serde::Serialize)]
pub struct DeployRendererProfileStatus {
    pub profile: String,
    pub catalog_match: bool,
    pub source: &'static str,
}

pub fn deploy_renderer_profile_from_env() -> String {
    if let Ok(v) = std::env::var("LERTIVAINT_DEPLOY_RENDERER_PROFILE") {
        if !v.is_empty() {
            return v;
        }
    }
    std::env::var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE").unwrap_or_default()
}

pub fn deploy_renderer_profile_status() -> DeployRendererProfileStatus {
    let from_deploy = std::env::var("LERTIVAINT_DEPLOY_RENDERER_PROFILE")
        .ok()
        .filter(|s| !s.is_empty());
    let profile = from_deploy
        .clone()
        .or_else(|| std::env::var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE").ok())
        .unwrap_or_default();
    let source = if from_deploy.is_some() {
        "deploy"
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn deploy_profile_prefers_deploy_env() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_DEPLOY_RENDERER_PROFILE", "osr-e2e");
        std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE", "store-sigv4");
        assert_eq!(deploy_renderer_profile_from_env(), "osr-e2e");
        let st = deploy_renderer_profile_status();
        assert_eq!(st.source, "deploy");
        std::env::remove_var("LERTIVAINT_DEPLOY_RENDERER_PROFILE");
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE");
    }
}
