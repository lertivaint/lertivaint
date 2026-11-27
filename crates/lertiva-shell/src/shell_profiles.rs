//! S19 — çoklu kabuk profili (ayrı persist + kayıt defteri).

use crate::{config_base_dir, persist_path_for_profile, ShellError};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_PROFILE_ID: &str = "default";

pub const PROFILE_ACCENT_COLORS: [&str; 8] = [
    "#1a73e8", "#e37400", "#0d904f", "#d01884", "#9334e6", "#c5221f", "#12a4af", "#5f6368",
];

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

pub fn sanitize_profile_color(raw: &str) -> Result<String, ShellError> {
    let t = raw.trim();
    for c in PROFILE_ACCENT_COLORS {
        if c.eq_ignore_ascii_case(t) {
            return Ok(c.to_string());
        }
    }
    Err(ShellError::InvalidProfileColor)
}

pub fn default_profile_color(profile_index: usize) -> String {
    PROFILE_ACCENT_COLORS[profile_index % PROFILE_ACCENT_COLORS.len()].into()
}

fn default_entry_color() -> String {
    default_profile_color(0)
}

const REGISTRY_VERSION: u32 = 1;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellProfileEntry {
    pub id: String,
    pub label: String,
    #[serde(default = "default_entry_color")]
    pub color: String,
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

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellProfileInsight {
    pub profile_id: String,
    pub label: String,
    pub color: String,
    pub bookmark_count: usize,
    pub open_tab_count: usize,
    pub closed_tab_count: usize,
    pub extension_count: usize,
    pub is_active: bool,
}

pub const PROFILE_BUNDLE_CONTRACT: &str = "cpf4-profile-bundle-v1";

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellProfileExportBundle {
    pub contract: String,
    pub exported_at_unix_secs: u64,
    pub profile: ShellProfileEntry,
    pub insight: ShellProfileInsight,
    pub persist_relpath: Option<String>,
}

impl Default for ShellProfileRegistry {
    fn default() -> Self {
        Self {
            version: REGISTRY_VERSION,
            active_profile_id: DEFAULT_PROFILE_ID.into(),
            profiles: vec![ShellProfileEntry {
                id: DEFAULT_PROFILE_ID.into(),
                label: "Default".into(),
                color: default_entry_color(),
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
                for (i, p) in reg.profiles.iter_mut().enumerate() {
                    if p.color.trim().is_empty() {
                        p.color = default_profile_color(i);
                    }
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

    pub fn entry(&self, profile_id: &str) -> Option<&ShellProfileEntry> {
        let id = sanitize_profile_id(profile_id).ok()?;
        self.profiles.iter().find(|p| p.id == id)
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
        let color = default_profile_color(self.profiles.len());
        let entry = ShellProfileEntry {
            id: id.clone(),
            label: trimmed.to_string(),
            color,
        };
        self.profiles.push(entry.clone());
        self.save()?;
        Ok(entry)
    }

    pub fn rename_profile(&mut self, profile_id: &str, label: &str) -> Result<(), ShellError> {
        let id = sanitize_profile_id(profile_id)?;
        let trimmed = label.trim();
        if trimmed.is_empty() {
            return Err(ShellError::ProfileLabelEmpty);
        }
        let entry = self
            .profiles
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or(ShellError::ProfileNotFound)?;
        entry.label = trimmed.to_string();
        self.save()
    }

    pub fn set_profile_color(&mut self, profile_id: &str, color: &str) -> Result<(), ShellError> {
        let id = sanitize_profile_id(profile_id)?;
        let color = sanitize_profile_color(color)?;
        let entry = self
            .profiles
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or(ShellError::ProfileNotFound)?;
        entry.color = color;
        self.save()
    }

    pub fn delete_profile(&mut self, profile_id: &str) -> Result<bool, ShellError> {
        let id = sanitize_profile_id(profile_id)?;
        if id == DEFAULT_PROFILE_ID || self.profiles.len() <= 1 {
            return Err(ShellError::ProfileDeleteForbidden);
        }
        if !self.profile_exists(&id) {
            return Err(ShellError::ProfileNotFound);
        }
        let was_active = self.active_profile_id == id;
        self.profiles.retain(|p| p.id != id);
        if was_active {
            self.active_profile_id = DEFAULT_PROFILE_ID.into();
        }
        self.save()?;
        let persist = persist_path_for_profile(&id)?;
        if let Some(parent) = persist.parent() {
            let _ = fs::remove_dir_all(parent);
        }
        Ok(was_active)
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

fn insight_from_persist_file(profile_id: &str) -> Result<(usize, usize, usize), ShellError> {
    let path = persist_path_for_profile(profile_id)?;
    if !path.is_file() {
        return Ok((0, 0, 0));
    }
    let text = fs::read_to_string(&path).map_err(|_| ShellError::PersistPathUnavailable)?;
    let v: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| ShellError::PersistPathUnavailable)?;
    let open_tab_count = v
        .get("tabs")
        .and_then(|t| t.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let bookmark_count = v
        .get("bookmark_nodes")
        .and_then(|t| t.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let closed_tab_count = v
        .get("closed_tabs")
        .and_then(|t| t.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    Ok((bookmark_count, open_tab_count, closed_tab_count))
}

pub fn profile_data_dir(profile_id: &str) -> Result<PathBuf, ShellError> {
    let persist = persist_path_for_profile(profile_id)?;
    persist
        .parent()
        .map(Path::to_path_buf)
        .ok_or(ShellError::PersistPathUnavailable)
}

/// Profil dizinindeki `extensions/` altındaki kurulu paket sayısı.
pub fn profile_extension_install_count(profile_id: &str) -> usize {
    let Ok(dir) = profile_data_dir(profile_id) else {
        return 0;
    };
    let ext = dir.join("extensions");
    if !ext.is_dir() {
        return 0;
    }
    fs::read_dir(ext)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter(|e| {
                    e.path().is_dir()
                        || e.file_name()
                            .to_string_lossy()
                            .eq_ignore_ascii_case("manifest.json")
                })
                .count()
        })
        .unwrap_or(0)
}

fn attach_extension_count(mut insight: ShellProfileInsight) -> ShellProfileInsight {
    insight.extension_count = profile_extension_install_count(&insight.profile_id);
    insight
}

pub fn profile_insight(
    registry: &ShellProfileRegistry,
    profile_id: &str,
    active_profile_id: &str,
) -> Result<ShellProfileInsight, ShellError> {
    let id = sanitize_profile_id(profile_id)?;
    let entry = registry
        .entry(&id)
        .ok_or(ShellError::ProfileNotFound)?
        .clone();
    let (bookmark_count, open_tab_count, closed_tab_count) = insight_from_persist_file(&id)?;
    Ok(attach_extension_count(ShellProfileInsight {
        profile_id: entry.id,
        label: entry.label,
        color: entry.color,
        bookmark_count,
        open_tab_count,
        closed_tab_count,
        extension_count: 0,
        is_active: active_profile_id == id,
    }))
}

pub fn profile_insight_live(
    registry: &ShellProfileRegistry,
    shell: &crate::ShellState,
) -> Result<ShellProfileInsight, ShellError> {
    let entry = registry
        .entry(&shell.profile_id)
        .ok_or(ShellError::ProfileNotFound)?
        .clone();
    Ok(attach_extension_count(ShellProfileInsight {
        profile_id: entry.id.clone(),
        label: entry.label,
        color: entry.color,
        bookmark_count: shell.bookmark_count_for_insight(),
        open_tab_count: shell.tabs.len(),
        closed_tab_count: shell.closed_tab_count_for_insight(),
        extension_count: 0,
        is_active: true,
    }))
}

pub fn write_profile_export_bundle(
    insight: &ShellProfileInsight,
    entry: &ShellProfileEntry,
) -> Result<PathBuf, ShellError> {
    let dir = profile_data_dir(&insight.profile_id)?;
    fs::create_dir_all(&dir).map_err(|_| ShellError::PersistPathUnavailable)?;
    let bundle = ShellProfileExportBundle {
        contract: PROFILE_BUNDLE_CONTRACT.into(),
        exported_at_unix_secs: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
        profile: entry.clone(),
        insight: insight.clone(),
        persist_relpath: crate::cpf4r4_profiles::profile_persist_relative_suffix(
            &insight.profile_id,
        ),
    };
    let json =
        serde_json::to_string_pretty(&bundle).map_err(|_| ShellError::PersistPathUnavailable)?;
    let path = dir.join("profile-bundle.json");
    fs::write(&path, json).map_err(|_| ShellError::PersistPathUnavailable)?;
    Ok(path)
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
        let _env = crate::ShellTestEnvScratch::new(&dir);
        std::env::remove_var("LERTIVAINT_SHELL_PERSIST");
        let mut reg = ShellProfileRegistry::load_or_create().unwrap();
        assert_eq!(reg.active_profile_id, DEFAULT_PROFILE_ID);
        let work = reg.create_profile("Work").unwrap();
        assert_eq!(work.id, "work");
        assert!(reg.profile_exists("work"));
        reg.set_active("work").unwrap();
        assert_eq!(reg.active_profile_id, "work");
        reg.rename_profile("work", "Office").unwrap();
        assert_eq!(reg.entry("work").unwrap().label, "Office");
        reg.set_profile_color("work", "#0d904f").unwrap();
        assert_eq!(reg.entry("work").unwrap().color, "#0d904f");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn profile_export_bundle_roundtrip() {
        let _g = SHELL_TEST_ENV_LOCK.lock().unwrap();
        let dir = std::env::temp_dir().join(format!("lertiva-prof-exp-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let _env = crate::ShellTestEnvScratch::new(&dir);
        std::env::remove_var("LERTIVAINT_SHELL_PERSIST");
        let reg = ShellProfileRegistry::load_or_create().unwrap();
        let entry = reg.entry(DEFAULT_PROFILE_ID).unwrap().clone();
        let insight = ShellProfileInsight {
            profile_id: DEFAULT_PROFILE_ID.into(),
            label: entry.label.clone(),
            color: entry.color.clone(),
            bookmark_count: 2,
            open_tab_count: 1,
            closed_tab_count: 0,
            extension_count: 3,
            is_active: true,
        };
        let path = write_profile_export_bundle(&insight, &entry).unwrap();
        assert!(path.is_file());
        let text = fs::read_to_string(&path).unwrap();
        let bundle: ShellProfileExportBundle = serde_json::from_str(&text).unwrap();
        assert_eq!(bundle.contract, PROFILE_BUNDLE_CONTRACT);
        assert_eq!(bundle.insight.extension_count, 3);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn s19_cannot_delete_default_profile() {
        let _g = SHELL_TEST_ENV_LOCK.lock().unwrap();
        let dir = std::env::temp_dir().join(format!("lertiva-prof-del-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let _env = crate::ShellTestEnvScratch::new(&dir);
        std::env::remove_var("LERTIVAINT_SHELL_PERSIST");
        let mut reg = ShellProfileRegistry::load_or_create().unwrap();
        assert!(matches!(
            reg.delete_profile(DEFAULT_PROFILE_ID),
            Err(ShellError::ProfileDeleteForbidden)
        ));
        let _ = fs::remove_dir_all(&dir);
    }
}
