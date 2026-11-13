//! S19 — çoklu kabuk profili (ayrı persist + kayıt defteri).

use crate::{config_base_dir, ShellError};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const DEFAULT_PROFILE_ID: &str = "default";

/// Güvenli profil kimliği (a-z, 0-9, tire; max 48).
pub fn sanitize_profile_id(raw: &str) -> Result<String, ShellError> {
    let t = raw.trim().to_ascii_lowercase();
    if t.is_empty() || t.len() > 48 {
        return Err(ShellError::InvalidProfileId);
    }
    let mut out = String::new();
    for ch in t.chars() {
        match ch {
            'a'..='z' | '0'..='9' => out.push(ch),
            ' ' | '_' | '-' => {
                if !out.ends_with('-') {
                    out.push('-');
                }
            }
            _ => return Err(ShellError::InvalidProfileId),
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        return Err(ShellError::InvalidProfileId);
    }
    Ok(out)
}
const REGISTRY_VERSION: u32 = 1;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellProfileEntry {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellProfileRegistry {
    pub version: u32,
    pub active_profile_id: String,
    pub profiles: Vec<ShellProfileEntry>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellProfilesStatus {
    pub active_profile_id: String,
    pub profiles: Vec<ShellProfileEntry>,
}

impl Default for ShellProfileRegistry {
    fn default() -> Self {
        Self {
            version: REGISTRY_VERSION,
            active_profile_id: DEFAULT_PROFILE_ID.into(),
            profiles: vec![ShellProfileEntry {
                id: DEFAULT_PROFILE_ID.into(),
                label: "Default".into(),
            }],
        }
    }
}

impl ShellProfileRegistry {
    pub fn registry_path() -> Result<PathBuf, ShellError> {
        Ok(config_base_dir()?.join("lertivaint").join("profiles.json"))
    }

    pub fn legacy_shell_state_path() -> Result<PathBuf, ShellError> {
        Ok(config_base_dir()?
            .join("lertivaint")
            .join("shell-state.json"))
    }

    pub fn load_or_create() -> Result<Self, ShellError> {
        let path = Self::registry_path()?;
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(mut reg) = serde_json::from_str::<ShellProfileRegistry>(&text) {
                if reg.profiles.is_empty() {
                    reg = Self::default();
                }
                if !reg.profiles.iter().any(|p| p.id == reg.active_profile_id) {
                    reg.active_profile_id = reg.profiles[0].id.clone();
                }
                return Ok(reg);
            }
        }
        let mut reg = Self::default();
        reg.migrate_legacy_state()?;
        reg.save()?;
        Ok(reg)
    }

    fn migrate_legacy_state(&mut self) -> Result<(), ShellError> {
        let legacy = Self::legacy_shell_state_path()?;
        if !legacy.is_file() {
            return Ok(());
        }
        let target = crate::persist_path_for_profile(DEFAULT_PROFILE_ID)?;
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|_| ShellError::PersistPathUnavailable)?;
        }
        if !target.exists() {
            fs::copy(&legacy, &target).map_err(|_| ShellError::PersistPathUnavailable)?;
        }
        Ok(())
    }

    pub fn save(&self) -> Result<(), ShellError> {
        let path = Self::registry_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|_| ShellError::PersistPathUnavailable)?;
        }
        let json =
            serde_json::to_string_pretty(self).map_err(|_| ShellError::PersistPathUnavailable)?;
        fs::write(&path, json).map_err(|_| ShellError::PersistPathUnavailable)
    }

    pub fn status(&self) -> ShellProfilesStatus {
        ShellProfilesStatus {
            active_profile_id: self.active_profile_id.clone(),
            profiles: self.profiles.clone(),
        }
    }

    pub fn profile_exists(&self, profile_id: &str) -> bool {
        let id = sanitize_profile_id(profile_id).ok();
        id.is_some_and(|id| self.profiles.iter().any(|p| p.id == id))
    }

    pub fn create_profile(&mut self, label: &str) -> Result<ShellProfileEntry, ShellError> {
        let trimmed = label.trim();
        if trimmed.is_empty() {
            return Err(ShellError::ProfileLabelEmpty);
        }
        let base = sanitize_profile_id(trimmed)?;
        let mut id = base.clone();
        let mut n = 2u32;
        while self.profiles.iter().any(|p| p.id == id) {
            id = format!("{base}-{n}");
            n += 1;
        }
        let entry = ShellProfileEntry {
            id: id.clone(),
            label: trimmed.to_string(),
        };
        self.profiles.push(entry.clone());
        self.save()?;
        Ok(entry)
    }

    pub fn set_active(&mut self, profile_id: &str) -> Result<(), ShellError> {
        let id = sanitize_profile_id(profile_id)?;
        if !self.profile_exists(&id) {
            return Err(ShellError::ProfileNotFound);
        }
        self.active_profile_id = id;
        self.save()
    }
}

pub fn resolve_startup_profile_id(registry: &ShellProfileRegistry) -> String {
    if let Ok(from_env) = std::env::var("LERTIVAINT_SHELL_PROFILE") {
        if let Ok(id) = sanitize_profile_id(&from_env) {
            if registry.profile_exists(&id) {
                return id;
            }
        }
    }
    registry.active_profile_id.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SHELL_TEST_ENV_LOCK;

    #[test]
    fn s19_registry_roundtrip_and_create() {
        let _g = SHELL_TEST_ENV_LOCK.lock().unwrap();
        let dir = std::env::temp_dir().join(format!("lertiva-prof-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        std::env::remove_var("LERTIVAINT_SHELL_STATE");
        std::env::remove_var("LERTIVAINT_SHELL_PERSIST");
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::remove_var("HOME");
        let mut reg = ShellProfileRegistry::load_or_create().unwrap();
        assert_eq!(reg.active_profile_id, DEFAULT_PROFILE_ID);
        let work = reg.create_profile("Work").unwrap();
        assert_eq!(work.id, "work");
        assert!(reg.profile_exists("work"));
        reg.set_active("work").unwrap();
        assert_eq!(reg.active_profile_id, "work");
        std::env::remove_var("XDG_CONFIG_HOME");
        let _ = fs::remove_dir_all(&dir);
    }
}
