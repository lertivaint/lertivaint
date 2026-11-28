//! E9 — Web compatibility fixture catalog and production gate.

use serde::Deserialize;
use serde::Serialize;

/// Program E9 floor; B9 product target (see `verify-b9-web-compat-product.mjs`).
pub const FIXTURE_MIN_COUNT: usize = 50;
/// CPF-6 canlı golden hedefi (tam matris `fixtures.json`; Mac smoke alt küme).
pub const CPF6_GOLDEN_LIVE_TARGET: usize = 50;
/// C9 rakip kapısı — kategorili fixture tabanı.
pub const C9_COMPETITOR_FIXTURE_MIN: usize = 100;

const FIXTURES_JSON: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/web-compat/fixtures.json"
));

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WebCompatFixture {
    id: String,
    url: String,
    tier: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    #[allow(dead_code)]
    notes: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct WebCompatProductionGate {
    pub fixture_count: usize,
    pub fixtures_valid: bool,
    pub release_blocker_acknowledged: bool,
    pub strict_enabled: bool,
    pub production_ready: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum WebCompatValidationError {
    #[error("fixture {id}: unsupported url {url}")]
    UnsupportedUrl { id: String, url: String },
    #[error("JSON: {0}")]
    Json(#[from] serde_json::Error),
}

fn http_url_valid(url: &str) -> bool {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"));
    match rest {
        Some(r) => {
            let host = r.split('/').next().unwrap_or("");
            !host.is_empty() && !host.contains('@')
        }
        None => false,
    }
}

pub fn load_fixture_count() -> Result<usize, WebCompatValidationError> {
    let list: Vec<WebCompatFixture> = serde_json::from_str(FIXTURES_JSON)?;
    Ok(list.len())
}

pub fn validate_fixtures() -> Result<usize, WebCompatValidationError> {
    let list: Vec<WebCompatFixture> = serde_json::from_str(FIXTURES_JSON)?;
    for f in &list {
        if f.category.trim().is_empty() {
            return Err(WebCompatValidationError::UnsupportedUrl {
                id: f.id.clone(),
                url: format!("missing category on {}", f.id),
            });
        }
        if f.tier != "public" && f.tier != "internal" {
            return Err(WebCompatValidationError::UnsupportedUrl {
                id: f.id.clone(),
                url: format!("invalid tier {:?}", f.tier),
            });
        }
        if f.url.starts_with("lertiva://") {
            if f.url.len() <= "lertiva://".len() {
                return Err(WebCompatValidationError::UnsupportedUrl {
                    id: f.id.clone(),
                    url: f.url.clone(),
                });
            }
            continue;
        }
        if f.url.starts_with("https://") || f.url.starts_with("http://") {
            if !http_url_valid(&f.url) {
                return Err(WebCompatValidationError::UnsupportedUrl {
                    id: f.id.clone(),
                    url: f.url.clone(),
                });
            }
            continue;
        }
        return Err(WebCompatValidationError::UnsupportedUrl {
            id: f.id.clone(),
            url: f.url.clone(),
        });
    }
    Ok(list.len())
}

pub const PRODUCTION_WEB_COMPAT_PREF_ENV: &str = "LERTIVAINT_PRODUCTION_WEB_COMPAT";

/// Ayarlar paneli + persist (`ShellSettings.production_web_compat_enabled`); WC-2 dmg varsayılan açık.
pub fn production_web_compat_preference_enabled() -> bool {
    std::env::var(PRODUCTION_WEB_COMPAT_PREF_ENV)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(true)
}

/// Explorer sürecine ayar yaz (`shell_update_settings` / persist yükleme).
pub fn sync_production_web_compat_process_env(enabled: bool) {
    std::env::set_var(
        PRODUCTION_WEB_COMPAT_PREF_ENV,
        if enabled { "1" } else { "0" },
    );
    std::env::set_var(
        "LERTIVAINT_WEB_COMPAT_STRICT",
        if enabled { "1" } else { "0" },
    );
    std::env::set_var(
        "LERTIVAINT_WEB_COMPAT_RELEASE_BLOCKER_ACK",
        if enabled { "1" } else { "0" },
    );
}

pub fn strict_enabled() -> bool {
    std::env::var("LERTIVAINT_WEB_COMPAT_STRICT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or_else(|_| production_web_compat_preference_enabled())
}

pub fn release_blocker_acknowledged() -> bool {
    std::env::var("LERTIVAINT_WEB_COMPAT_RELEASE_BLOCKER_ACK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or_else(|_| production_web_compat_preference_enabled())
}

pub fn distinct_fixture_categories() -> usize {
    let list: Vec<WebCompatFixture> = serde_json::from_str(FIXTURES_JSON).unwrap_or_default();
    let mut cats = std::collections::BTreeSet::new();
    for f in &list {
        let c = f.category.trim();
        if !c.is_empty() {
            cats.insert(c.to_string());
        }
    }
    cats.len()
}

/// Saha özet bandı: günlük beta vs strict üretim kapısı.
pub fn web_compat_field_tier(
    strict_enabled: bool,
    production_ready: bool,
    fixtures_valid: bool,
) -> &'static str {
    if production_ready && strict_enabled {
        "production_gate"
    } else if fixtures_valid {
        if cfg!(target_os = "macos") {
            "beta_daily"
        } else {
            "ci_matrix"
        }
    } else {
        "catalog_stub"
    }
}

/// CPF-6 program R0 rubrik (~40–55 beta Intel günlük sürücü).
#[allow(clippy::too_many_arguments)]
pub fn cpf6_field_completeness_percent(
    fixture_catalog_ready: bool,
    c9_fixture_floor_ready: bool,
    golden_live_subset_ready: bool,
    golden_smoke_script_ready: bool,
    settings_breakage_report_surface_ready: bool,
    settings_wpt_subset_surface_ready: bool,
    golden_fifty_catalog_ready: bool,
    production_gate_ready: bool,
) -> u8 {
    let mut score = 20u8;
    if fixture_catalog_ready {
        score = score.saturating_add(10);
    }
    if c9_fixture_floor_ready {
        score = score.saturating_add(10);
    }
    if golden_live_subset_ready {
        score = score.saturating_add(10);
    }
    if golden_smoke_script_ready {
        score = score.saturating_add(10);
    }
    if settings_breakage_report_surface_ready {
        score = score.saturating_add(10);
    }
    if settings_wpt_subset_surface_ready {
        score = score.saturating_add(10);
    }
    if golden_fifty_catalog_ready {
        score = score.saturating_add(10);
    }
    if production_gate_ready {
        score = score.saturating_add(10);
    }
    score.min(100)
}

/// WC-6 — rubrik tavanı (saha %100 hedef).
pub fn cpf6_field_completeness_ceiling() -> u8 {
    100
}

/// macOS günlük dmg signoff eşiği (WC-6.2).
pub const CPF6_FIELD_MACOS_DAILY_MIN_PERCENT: u8 = 95;

/// Linux/CI matrix rubrik tabanı (non-mac).
pub const CPF6_FIELD_CI_MATRIX_MIN_PERCENT: u8 = 80;

/// İki platform ortalaması (WC-6 çapraz kontrol).
pub const CPF6_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT: u8 = 90;

pub fn cpf6_field_100_operator_targets_met(macos: u8, ci_matrix: u8) -> bool {
    macos >= CPF6_FIELD_MACOS_DAILY_MIN_PERCENT
        && ci_matrix >= CPF6_FIELD_CI_MATRIX_MIN_PERCENT
        && (u16::from(macos) + u16::from(ci_matrix)) / 2
            >= u16::from(CPF6_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT)
}

pub fn evaluate_web_compat_production_gate() -> WebCompatProductionGate {
    let fixture_count = load_fixture_count().unwrap_or(0);
    let fixtures_valid = validate_fixtures()
        .map(|n| n >= FIXTURE_MIN_COUNT)
        .unwrap_or(false);
    let release_blocker_acknowledged = release_blocker_acknowledged();
    let strict_enabled = strict_enabled();
    let production_ready = strict_enabled
        && fixtures_valid
        && release_blocker_acknowledged
        && fixture_count >= FIXTURE_MIN_COUNT;
    WebCompatProductionGate {
        fixture_count,
        fixtures_valid,
        release_blocker_acknowledged,
        strict_enabled,
        production_ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_catalog_meets_minimum() {
        let n = validate_fixtures().expect("fixtures");
        assert!(n >= FIXTURE_MIN_COUNT);
    }

    #[test]
    fn b9_fixtures_have_category_labels() {
        const RAW: &str = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../testdata/web-compat/fixtures.json"
        ));
        let list: Vec<WebCompatFixture> = serde_json::from_str(RAW).expect("json");
        assert!(list.len() >= FIXTURE_MIN_COUNT);
        assert!(list.iter().all(|f| !f.category.trim().is_empty()));
    }

    #[test]
    fn cpf6_fixture_catalog_meets_c9_minimum() {
        let n = validate_fixtures().expect("fixtures");
        assert!(n >= C9_COMPETITOR_FIXTURE_MIN);
    }

    #[test]
    fn cpf6_field_tier_and_rubric() {
        assert!(!web_compat_field_tier(false, false, false).is_empty());
        let pct = cpf6_field_completeness_percent(true, true, true, true, true, true, true, false);
        assert!((50..=100).contains(&pct));
    }

    #[test]
    fn wc2_production_web_compat_pref_defaults_strict() {
        use crate::test_util::ENV_LOCK;
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::remove_var(PRODUCTION_WEB_COMPAT_PREF_ENV);
        std::env::remove_var("LERTIVAINT_WEB_COMPAT_STRICT");
        std::env::remove_var("LERTIVAINT_WEB_COMPAT_RELEASE_BLOCKER_ACK");
        assert!(production_web_compat_preference_enabled());
        assert!(strict_enabled());
        assert!(release_blocker_acknowledged());
        sync_production_web_compat_process_env(false);
        assert!(!strict_enabled());
        sync_production_web_compat_process_env(true);
        assert!(strict_enabled());
    }

    #[test]
    fn wc6_field_completeness_ceiling_is_100() {
        assert_eq!(cpf6_field_completeness_ceiling(), 100);
    }

    #[test]
    fn wc6_field_100_operator_targets() {
        assert!(cpf6_field_100_operator_targets_met(96, 85));
        assert!(!cpf6_field_100_operator_targets_met(94, 85));
    }

    #[test]
    fn gate_ready_under_strict_env() {
        use crate::test_util::ENV_LOCK;
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_WEB_COMPAT_STRICT", "1");
        std::env::set_var("LERTIVAINT_WEB_COMPAT_RELEASE_BLOCKER_ACK", "1");
        let gate = evaluate_web_compat_production_gate();
        assert!(gate.production_ready);
        std::env::remove_var("LERTIVAINT_WEB_COMPAT_STRICT");
        std::env::remove_var("LERTIVAINT_WEB_COMPAT_RELEASE_BLOCKER_ACK");
    }
}
