//! ADR-471 F6.2 — AB arama motoru seçim ekranı iskeleti.

use crate::search_dispatch_metrics::region_iso_for_metrics;
use crate::search_region_policy::{is_eu_jurisdiction, search_engine_allowed_in_region};
use crate::shell_settings::{SearchEngine, ShellSettings};
use crate::ShellError;
use serde::Serialize;

pub const SEARCH_EU_CHOICE_CONTRACT: &str = "search-eu-choice-v1";

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct EuSearchChoiceStatus {
    pub contract: String,
    pub required: bool,
    pub region_iso: String,
    pub completed: bool,
}

pub fn eu_search_choice_status(settings: &ShellSettings) -> EuSearchChoiceStatus {
    let region_iso = region_iso_for_metrics();
    let required = eu_search_choice_required(settings, &region_iso);
    EuSearchChoiceStatus {
        contract: SEARCH_EU_CHOICE_CONTRACT.into(),
        required,
        region_iso,
        completed: settings.eu_search_engine_choice_completed,
    }
}

pub fn eu_search_choice_required(settings: &ShellSettings, region_iso: &str) -> bool {
    is_eu_jurisdiction(region_iso) && !settings.eu_search_engine_choice_completed
}

pub fn apply_eu_search_choice(
    settings: &mut ShellSettings,
    engine: SearchEngine,
) -> Result<(), ShellError> {
    let region_iso = region_iso_for_metrics();
    if !is_eu_jurisdiction(&region_iso) {
        return Err(ShellError::Persist(
            "eu search choice not required for region".into(),
        ));
    }
    if !search_engine_allowed_in_region(engine, &region_iso) {
        return Err(ShellError::Persist(
            "search engine not allowed in region".into(),
        ));
    }
    settings.search_engine = engine;
    settings.eu_search_engine_choice_completed = true;
    settings.validate()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn eu_choice_required_for_de_until_completed() {
        let settings = ShellSettings::default();
        assert!(eu_search_choice_required(&settings, "DE"));
        let mut s = settings;
        s.eu_search_engine_choice_completed = true;
        assert!(!eu_search_choice_required(&s, "DE"));
    }

    #[test]
    fn eu_choice_not_required_for_tr() {
        let settings = ShellSettings::default();
        assert!(!eu_search_choice_required(&settings, "TR"));
    }

    #[test]
    fn eu_validate_blocks_bing_until_choice_completed() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: test-only env lock
        unsafe { std::env::set_var(crate::search_dispatch_metrics::ENV_REGION_ISO, "DE") };
        let settings = ShellSettings {
            search_engine: SearchEngine::Bing,
            ..Default::default()
        };
        let err = settings.validate().expect_err("bing before eu choice");
        match err {
            crate::ShellError::Persist(msg) => assert!(msg.contains("eu search")),
            other => panic!("unexpected error: {other:?}"),
        }
        unsafe { std::env::remove_var(crate::search_dispatch_metrics::ENV_REGION_ISO) };
    }

    #[test]
    fn eu_validate_allows_ddg_before_choice() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        unsafe { std::env::set_var(crate::search_dispatch_metrics::ENV_REGION_ISO, "DE") };
        let settings = ShellSettings {
            search_engine: SearchEngine::DuckDuckGo,
            ..Default::default()
        };
        settings.validate().expect("ddg ok before eu choice");
        unsafe { std::env::remove_var(crate::search_dispatch_metrics::ENV_REGION_ISO) };
    }
}
