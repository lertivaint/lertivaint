//! S16+ (P1) — kabuk ayarları (ana sayfa, arama, yer imi çubuğu, indirme dizini).

use crate::{normalize_navigation_url, ShellError};

/// Ürün yeni sekme; masaüstü UI bunu yerel `start.html` ile eşler (X-Frame / vitrin embed yok).
pub const PRODUCT_NEWTAB_HOME: &str = "https://newtab.lertivaint/";
/// Chrome `chrome://downloads` — masaüstü UI `downloads.html` ile eşler.
pub const PRODUCT_DOWNLOADS_HOME: &str = "https://downloads.lertivaint/";
/// Chrome `chrome://history` — masaüstü UI `history.html` ile eşler.
pub const PRODUCT_HISTORY_HOME: &str = "https://history.lertivaint/";
/// Chrome site izinleri — `permissions.html` (chrome://settings/content benzeri).
pub const PRODUCT_PERMISSIONS_HOME: &str = "https://permissions.lertivaint/";
/// CPF-3 akıcılık diagnostik — `fluidity.html` (chrome://fluidity benzeri).
pub const PRODUCT_FLUIDITY_HOME: &str = "https://fluidity.lertivaint/";
use lertiva_net::Url;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ShellStartupMode {
    #[default]
    RestoreLastSession,
    OpenHomepage,
    OpenStartupPages,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchEngine {
    /// Omnibox’ta nokta içeren girdiler `https://…` (mevcut davranış).
    DefaultHost,
    /// Anlaşmalı dağıtım — ADR-470 (Bing partner `PC=` via `LERTIVAINT_BING_PC`).
    Bing,
    DuckDuckGo,
}

/// CPF-4 settings tree S2 — third-party çerez politikası (Chrome ölçeği UI + profil persist).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThirdPartyCookiesPolicy {
    AllowAll,
    #[default]
    BlockThirdParty,
    BlockAll,
}

/// CPF-4 settings tree S4 — arayüz dili tercihi.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum UiLocalePreference {
    #[default]
    MatchSystem,
    En,
    Tr,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellSettings {
    pub homepage_url: String,
    pub search_engine: SearchEngine,
    /// ADR-471 F6.2 — AB DMA arama motoru seçim ekranı tamamlandı.
    #[serde(default)]
    pub eu_search_engine_choice_completed: bool,
    pub bookmark_bar_visible: bool,
    /// Boş → platform varsayılanı (`~/.config/lertivaint/downloads`).
    pub download_directory: String,
    pub startup_mode: ShellStartupMode,
    /// `open_startup_pages` modunda açılacak URL listesi (sırayla sekmeler).
    #[serde(default)]
    pub startup_pages: Vec<String>,
    /// Yeni sekmeler için varsayılan yakınlaştırma (0.5–3.0).
    pub default_zoom_factor: f32,
    /// Site başına yakınlaştırmayı hatırla (S22).
    #[serde(default = "default_remember_site_zoom")]
    pub remember_site_zoom: bool,
    /// Araç çubuğunda ana sayfa düğmesini göster (S23).
    #[serde(default = "default_show_home_button")]
    pub show_home_button: bool,
    /// Her indirmede hedef yolu kullanıcıdan iste (S25; UI/Tauri `destination_path`).
    #[serde(default)]
    pub ask_where_to_save_each_time: bool,
    /// Alt+Home ile ana sayfaya git (S26).
    #[serde(default = "default_home_keyboard_shortcut")]
    pub home_keyboard_shortcut: bool,
    /// Ctrl+J ile indirme rafına odaklan (S28).
    #[serde(default = "default_downloads_shelf_keyboard_shortcut")]
    pub downloads_shelf_keyboard_shortcut: bool,
    /// Ctrl+H ile tarama geçmişi panelini aç (S32).
    #[serde(default = "default_history_keyboard_shortcut")]
    pub history_keyboard_shortcut: bool,
    /// Ctrl+Shift+E ile site izinleri panelini aç (S35).
    #[serde(default = "default_site_permissions_keyboard_shortcut")]
    pub site_permissions_keyboard_shortcut: bool,
    /// Ctrl+, ile kabuk ayarları panelini aç (S40).
    #[serde(default = "default_shell_settings_keyboard_shortcut")]
    pub shell_settings_keyboard_shortcut: bool,
    /// Başarısız indirme satırında Enter/Space ile yeniden dene (S41).
    #[serde(default = "default_download_failed_enter_retries")]
    pub download_failed_enter_retries: bool,
    /// Ctrl+Shift+J ile aktif sayfayı indir (S43).
    #[serde(default = "default_active_download_keyboard_shortcut")]
    pub active_download_keyboard_shortcut: bool,
    /// Ctrl+F ile sayfada bul çubuğunu aç (S44).
    #[serde(default = "default_find_in_page_keyboard_shortcut")]
    pub find_in_page_keyboard_shortcut: bool,
    /// Ctrl+L ile omnibox’a odaklan (S45).
    #[serde(default = "default_omnibox_keyboard_shortcut")]
    pub omnibox_keyboard_shortcut: bool,
    /// Ctrl+R ile sayfayı yenile (S46).
    #[serde(default = "default_refresh_keyboard_shortcut")]
    pub refresh_keyboard_shortcut: bool,
    /// Ctrl+W ile aktif sekmeyi kapat (S47).
    #[serde(default = "default_close_tab_keyboard_shortcut")]
    pub close_tab_keyboard_shortcut: bool,
    /// Ctrl+← / Ctrl+→ ile geri/ileri (S48).
    #[serde(default = "default_history_navigation_keyboard_shortcut")]
    pub history_navigation_keyboard_shortcut: bool,
    /// Ctrl++/Ctrl+-/Ctrl+0 ile yakınlaştırma (S49).
    #[serde(default = "default_zoom_keyboard_shortcut")]
    pub zoom_keyboard_shortcut: bool,
    /// Ctrl+Shift+T/P/G sekme gelişmiş kısayolları (S50).
    #[serde(default = "default_tab_shift_chord_keyboard_shortcut")]
    pub tab_shift_chord_keyboard_shortcut: bool,
    /// CPF-5 SF-2 — macOS gömülü dmg: enforce + seatbelt (yeniden başlatma gerekir).
    #[serde(default = "default_production_sandbox_enabled")]
    pub production_sandbox_enabled: bool,
    /// CPF-6 WC-2 — web uyumluluk üretim kapısı (`LERTIVAINT_WEB_COMPAT_STRICT` + ack).
    #[serde(default = "default_production_web_compat_enabled")]
    pub production_web_compat_enabled: bool,
    /// CPF-7 EX-2 — uzantılar üretim kapısı (`LERTIVAINT_EXTENSIONS_STRICT` + sideload ack).
    #[serde(default = "default_production_extensions_enabled")]
    pub production_extensions_enabled: bool,
    /// chrome://settings/system — GPU hızlandırma tercihi (yeniden başlatma gerektirir).
    #[serde(default = "default_hardware_acceleration_enabled")]
    pub hardware_acceleration_enabled: bool,
    /// Uygulama kapatıldığında arka planda çalışmaya devam et.
    #[serde(default = "default_continue_running_in_background")]
    pub continue_running_in_background: bool,
    /// CPF-4 settings S2 — üçüncü taraf çerezleri.
    #[serde(default)]
    pub third_party_cookies_policy: ThirdPartyCookiesPolicy,
    /// CPF-4 settings S2 — DNT isteği (motor henüz tam uygulamasa da profilde saklanır).
    #[serde(default)]
    pub send_do_not_track: bool,
    /// CPF-4 settings S2 — tüm pencereler kapanınca çerez/site verisi temizle.
    #[serde(default)]
    pub clear_cookies_on_exit: bool,
    /// CPF-4 settings S3 — otomatik doldurma ana anahtarı.
    #[serde(default = "default_autofill_enabled")]
    pub autofill_enabled: bool,
    /// CPF-4 settings S3 — parolaları kaydetmeyi öner.
    #[serde(default = "default_offer_to_save_passwords")]
    pub offer_to_save_passwords: bool,
    /// CPF-4 settings S3 — adres otomatik doldurma.
    #[serde(default = "default_autofill_addresses")]
    pub autofill_addresses: bool,
    /// CPF-4 settings S3 — ödeme yöntemi otomatik doldurma.
    #[serde(default)]
    pub autofill_payment_methods: bool,
    /// CPF-4 settings S5 — bellek tasarrufu (Chrome ölçeği UI).
    #[serde(default)]
    pub memory_saver_enabled: bool,
    /// CPF-4 settings S5 — sayfa ön yükleme.
    #[serde(default = "default_preload_pages_enabled")]
    pub preload_pages_enabled: bool,
    /// CPF-4 settings S6 — güçlendirilmiş odak halkası (kabuk kromu).
    #[serde(default = "default_enhanced_focus_rings_enabled")]
    pub enhanced_focus_rings_enabled: bool,
    /// CPF-4 settings S6 — sistem tercihinden bağımsız azaltılmış hareket.
    #[serde(default)]
    pub force_reduced_motion: bool,
    /// CPF-4 settings S4 — arayüz dili (Chrome ölçeği).
    #[serde(default)]
    pub ui_locale_preference: UiLocalePreference,
    /// CPF-4 settings S4 — yazım denetimi.
    #[serde(default = "default_spellcheck_enabled")]
    pub spellcheck_enabled: bool,
}

fn default_preload_pages_enabled() -> bool {
    true
}

fn default_enhanced_focus_rings_enabled() -> bool {
    true
}

fn default_spellcheck_enabled() -> bool {
    true
}

fn default_autofill_enabled() -> bool {
    true
}

fn default_offer_to_save_passwords() -> bool {
    true
}

fn default_autofill_addresses() -> bool {
    true
}

fn default_hardware_acceleration_enabled() -> bool {
    true
}

fn default_continue_running_in_background() -> bool {
    true
}

fn default_production_sandbox_enabled() -> bool {
    true
}

fn default_production_web_compat_enabled() -> bool {
    true
}

fn default_production_extensions_enabled() -> bool {
    true
}

fn default_tab_shift_chord_keyboard_shortcut() -> bool {
    true
}

fn default_zoom_keyboard_shortcut() -> bool {
    true
}

fn default_history_navigation_keyboard_shortcut() -> bool {
    true
}

fn default_close_tab_keyboard_shortcut() -> bool {
    true
}

fn default_refresh_keyboard_shortcut() -> bool {
    true
}

fn default_omnibox_keyboard_shortcut() -> bool {
    true
}

fn default_find_in_page_keyboard_shortcut() -> bool {
    true
}

fn default_active_download_keyboard_shortcut() -> bool {
    true
}

fn default_download_failed_enter_retries() -> bool {
    true
}

fn default_shell_settings_keyboard_shortcut() -> bool {
    true
}

fn default_site_permissions_keyboard_shortcut() -> bool {
    true
}

fn default_history_keyboard_shortcut() -> bool {
    true
}

fn default_downloads_shelf_keyboard_shortcut() -> bool {
    true
}

fn default_home_keyboard_shortcut() -> bool {
    true
}

fn default_remember_site_zoom() -> bool {
    true
}

fn default_show_home_button() -> bool {
    true
}

impl Default for ShellSettings {
    fn default() -> Self {
        Self {
            homepage_url: PRODUCT_NEWTAB_HOME.into(),
            search_engine: default_search_engine_for_release_channel(),
            eu_search_engine_choice_completed: false,
            bookmark_bar_visible: true,
            download_directory: String::new(),
            startup_mode: ShellStartupMode::default(),
            startup_pages: Vec::new(),
            default_zoom_factor: 1.0,
            remember_site_zoom: true,
            show_home_button: true,
            ask_where_to_save_each_time: false,
            home_keyboard_shortcut: true,
            downloads_shelf_keyboard_shortcut: true,
            history_keyboard_shortcut: true,
            site_permissions_keyboard_shortcut: true,
            shell_settings_keyboard_shortcut: true,
            download_failed_enter_retries: true,
            active_download_keyboard_shortcut: true,
            find_in_page_keyboard_shortcut: true,
            omnibox_keyboard_shortcut: true,
            refresh_keyboard_shortcut: true,
            close_tab_keyboard_shortcut: true,
            history_navigation_keyboard_shortcut: true,
            zoom_keyboard_shortcut: true,
            tab_shift_chord_keyboard_shortcut: true,
            production_sandbox_enabled: true,
            production_web_compat_enabled: true,
            production_extensions_enabled: true,
            hardware_acceleration_enabled: true,
            continue_running_in_background: true,
            third_party_cookies_policy: ThirdPartyCookiesPolicy::default(),
            send_do_not_track: false,
            clear_cookies_on_exit: false,
            autofill_enabled: true,
            offer_to_save_passwords: true,
            autofill_addresses: true,
            autofill_payment_methods: false,
            memory_saver_enabled: false,
            preload_pages_enabled: true,
            enhanced_focus_rings_enabled: true,
            force_reduced_motion: false,
            ui_locale_preference: UiLocalePreference::default(),
            spellcheck_enabled: true,
        }
    }
}

/// Dil / yazım tercihleri (best-effort env).
pub fn sync_language_prefs_process_env(settings: &ShellSettings) {
    match settings.ui_locale_preference {
        UiLocalePreference::MatchSystem => {
            std::env::remove_var("LERTIVAINT_LOCALE");
        }
        UiLocalePreference::En => {
            std::env::set_var("LERTIVAINT_LOCALE", "en");
        }
        UiLocalePreference::Tr => {
            std::env::set_var("LERTIVAINT_LOCALE", "tr");
        }
    }
    std::env::set_var(
        "LERTIVAINT_SPELLCHECK",
        if settings.spellcheck_enabled {
            "1"
        } else {
            "0"
        },
    );
}

/// Erişilebilirlik tercihleri (best-effort env).
pub fn sync_accessibility_prefs_process_env(settings: &ShellSettings) {
    std::env::set_var(
        "LERTIVAINT_ENHANCED_FOCUS",
        if settings.enhanced_focus_rings_enabled {
            "1"
        } else {
            "0"
        },
    );
    std::env::set_var(
        "LERTIVAINT_REDUCED_MOTION_FORCE",
        if settings.force_reduced_motion {
            "1"
        } else {
            "0"
        },
    );
}

/// Performans tercihleri (best-effort env).
pub fn sync_performance_prefs_process_env(settings: &ShellSettings) {
    std::env::set_var(
        "LERTIVAINT_MEMORY_SAVER",
        if settings.memory_saver_enabled {
            "1"
        } else {
            "0"
        },
    );
    std::env::set_var(
        "LERTIVAINT_PRELOAD_PAGES",
        if settings.preload_pages_enabled {
            "1"
        } else {
            "0"
        },
    );
}

/// Renderer otomatik doldurma tercihleri (best-effort env).
pub fn sync_autofill_prefs_process_env(settings: &ShellSettings) {
    std::env::set_var(
        "LERTIVAINT_AUTOFILL_ENABLED",
        if settings.autofill_enabled { "1" } else { "0" },
    );
    std::env::set_var(
        "LERTIVAINT_AUTOFILL_SAVE_PASSWORDS",
        if settings.offer_to_save_passwords && settings.autofill_enabled {
            "1"
        } else {
            "0"
        },
    );
    std::env::set_var(
        "LERTIVAINT_AUTOFILL_ADDRESSES",
        if settings.autofill_addresses && settings.autofill_enabled {
            "1"
        } else {
            "0"
        },
    );
    std::env::set_var(
        "LERTIVAINT_AUTOFILL_PAYMENTS",
        if settings.autofill_payment_methods && settings.autofill_enabled {
            "1"
        } else {
            "0"
        },
    );
}

/// Renderer/CEF alt süreçleri için gizlilik tercihi env yansıması (best-effort).
pub fn sync_privacy_prefs_process_env(settings: &ShellSettings) {
    let tp = match settings.third_party_cookies_policy {
        ThirdPartyCookiesPolicy::AllowAll => "allow_all",
        ThirdPartyCookiesPolicy::BlockThirdParty => "block_third_party",
        ThirdPartyCookiesPolicy::BlockAll => "block_all",
    };
    std::env::set_var("LERTIVAINT_THIRD_PARTY_COOKIES", tp);
    std::env::set_var(
        "LERTIVAINT_SEND_DNT",
        if settings.send_do_not_track { "1" } else { "0" },
    );
    std::env::set_var(
        "LERTIVAINT_CLEAR_COOKIES_ON_EXIT",
        if settings.clear_cookies_on_exit {
            "1"
        } else {
            "0"
        },
    );
}

impl ShellSettings {
    pub fn validate(&self) -> Result<(), ShellError> {
        if self.homepage_url.trim().is_empty() {
            return Err(ShellError::InvalidHomepageUrl);
        }
        let _ = normalize_navigation_url(&self.homepage_url)?;
        if self.download_directory.contains('\0') {
            return Err(ShellError::InvalidDownloadDirectory);
        }
        if !self.default_zoom_factor.is_finite() {
            return Err(ShellError::InvalidZoomFactor);
        }
        let _ = self.clamped_default_zoom();
        if matches!(self.startup_mode, ShellStartupMode::OpenStartupPages) {
            for raw in &self.startup_pages {
                let t = raw.trim();
                if t.is_empty() {
                    continue;
                }
                let _ = normalize_navigation_url(t)?;
            }
        }
        let region_iso = crate::search_dispatch_metrics::region_iso_for_metrics();
        if !crate::search_region_policy::search_engine_allowed_in_region(
            self.search_engine,
            &region_iso,
        ) {
            return Err(ShellError::Persist(
                "search engine not allowed in region".into(),
            ));
        }
        if crate::search_eu_choice::eu_search_choice_required(self, &region_iso)
            && self.search_engine != SearchEngine::DuckDuckGo
        {
            return Err(ShellError::Persist(
                "eu search engine choice required".into(),
            ));
        }
        Ok(())
    }

    pub fn clamped_default_zoom(&self) -> f32 {
        self.default_zoom_factor.clamp(0.5, 3.0)
    }

    /// `LERTIVAINT_DOWNLOADS` → ayar → platform varsayılanı.
    pub fn resolve_download_directory(&self) -> Result<PathBuf, ShellError> {
        self.validate()?;
        if let Ok(p) = std::env::var("LERTIVAINT_DOWNLOADS") {
            return Ok(PathBuf::from(p));
        }
        let custom = self.download_directory.trim();
        if !custom.is_empty() {
            return Ok(PathBuf::from(custom));
        }
        crate::default_download_dir()
    }
}

/// Omnibox chip + öneri sıralaması (CPF-4R-1).
pub fn omnibox_looks_like_url(raw: &str) -> bool {
    looks_like_url(raw)
}

fn looks_like_url(raw: &str) -> bool {
    let t = raw.trim();
    if t.is_empty() {
        return false;
    }
    if t.contains("://") || t.starts_with("lertiva://") {
        return true;
    }
    !t.contains(' ') && !t.contains('\t') && t.contains('.')
}

pub use lertiva_net::{
    is_product_downloads_url, is_product_fluidity_url, is_product_history_url, is_product_newtab_url,
    is_product_permissions_url, is_shell_embedded_page_url,
};

/// E7 F2.4 — yeni profil / varsayılan ayarlar (persist edilmiş profiller etkilenmez).
pub fn default_search_engine_for_release_channel() -> SearchEngine {
    let ch = lertiva_core::distribution::release_channel();
    let channel_default = if ch.eq_ignore_ascii_case("stable") {
        SearchEngine::Bing
    } else {
        SearchEngine::DuckDuckGo
    };
    crate::search_region_policy::effective_default_search_engine(channel_default)
}

/// Omnibox / yeni sekme girdisi → URL (ayarlı arama motoru).
pub fn resolve_omnibox_input(settings: &ShellSettings, raw: &str) -> Result<Url, ShellError> {
    resolve_omnibox_input_surface(
        settings,
        raw,
        crate::search_provider::SearchDispatchSurface::Omnibox,
    )
}

/// Öneri satırları — aynı URL, dispatch sayaçları artmaz.
pub fn resolve_omnibox_suggestion_url(
    settings: &ShellSettings,
    raw: &str,
) -> Result<Url, ShellError> {
    resolve_omnibox_input_preview(
        settings,
        raw,
        crate::search_provider::SearchDispatchSurface::Suggestion,
    )
}

/// Önizleme (omnibox önerileri, invoke öncesi UI); `record_dispatch: false`.
pub fn resolve_omnibox_input_preview(
    settings: &ShellSettings,
    raw: &str,
    surface: crate::search_provider::SearchDispatchSurface,
) -> Result<Url, ShellError> {
    resolve_omnibox_input_with_options(settings, raw, surface, false)
}

/// Aynı çözümleme; Bing sayaçları için yüzey etiketi (NTP, öneri, omnibox).
pub fn resolve_omnibox_input_surface(
    settings: &ShellSettings,
    raw: &str,
    surface: crate::search_provider::SearchDispatchSurface,
) -> Result<Url, ShellError> {
    resolve_omnibox_input_with_options(settings, raw, surface, true)
}

fn resolve_omnibox_input_with_options(
    settings: &ShellSettings,
    raw: &str,
    surface: crate::search_provider::SearchDispatchSurface,
    record_dispatch: bool,
) -> Result<Url, ShellError> {
    settings.validate()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return normalize_navigation_url(&settings.homepage_url);
    }
    if looks_like_url(trimmed) {
        return normalize_navigation_url(trimmed);
    }
    if matches!(
        settings.search_engine,
        SearchEngine::DuckDuckGo | SearchEngine::Bing
    ) {
        let url = crate::search_provider::build_search_url_for_surface(
            settings.search_engine,
            trimmed,
            surface,
        )?;
        if record_dispatch && settings.search_engine == SearchEngine::Bing {
            crate::search_provider::record_search_dispatch(
                settings.search_engine,
                surface,
                crate::search_provider::resolve_search_revenue_eligible(settings.search_engine),
            );
        }
        return Ok(url);
    }
    normalize_navigation_url(trimmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn f24_default_search_engine_follows_release_channel() {
        let _guard = ENV_LOCK.lock().unwrap();
        // SAFETY: test-only single-threaded lock
        unsafe {
            std::env::set_var("LERTIVAINT_REGION_ISO", "TR");
            std::env::set_var("LERTIVAINT_RELEASE_CHANNEL", "stable");
        }
        assert_eq!(
            default_search_engine_for_release_channel(),
            SearchEngine::Bing
        );
        unsafe { std::env::set_var("LERTIVAINT_RELEASE_CHANNEL", "beta") };
        assert_eq!(
            default_search_engine_for_release_channel(),
            SearchEngine::DuckDuckGo
        );
        unsafe {
            std::env::remove_var("LERTIVAINT_RELEASE_CHANNEL");
            std::env::remove_var("LERTIVAINT_REGION_ISO");
        }
    }

    #[test]
    fn suggestion_search_url_matches_omnibox_for_bing() {
        let settings = ShellSettings {
            search_engine: SearchEngine::Bing,
            ..Default::default()
        };
        let q = "lertiva explorer";
        crate::search_provider::reset_search_dispatch_count_for_tests();
        let sug = resolve_omnibox_suggestion_url(&settings, q).unwrap();
        assert_eq!(crate::search_provider::search_dispatch_count_for_tests(), 0);
        let omni = resolve_omnibox_input(&settings, q).unwrap();
        assert_eq!(omni.to_string(), sug.to_string());
        assert_eq!(crate::search_provider::search_dispatch_count_for_tests(), 1);
    }

    #[test]
    fn s16_search_query_routes_to_bing() {
        let settings = ShellSettings {
            search_engine: SearchEngine::Bing,
            ..Default::default()
        };
        let u = resolve_omnibox_input(&settings, "lertiva explorer").unwrap();
        assert!(u.to_string().contains("bing.com/search"));
    }

    #[test]
    fn s16_search_query_routes_to_ddg() {
        let settings = ShellSettings {
            search_engine: SearchEngine::DuckDuckGo,
            ..Default::default()
        };
        let u = resolve_omnibox_input(&settings, "rust browser").unwrap();
        assert!(u.to_string().contains("duckduckgo.com"));
        assert!(u.to_string().contains("rust+browser"));
    }

    #[test]
    fn s16_empty_uses_homepage() {
        let settings = ShellSettings {
            homepage_url: "https://home.test/".into(),
            ..Default::default()
        };
        let u = resolve_omnibox_input(&settings, "").unwrap();
        assert!(u.to_string().contains("home.test"));
    }

    /// ADR-470 F5.3 — DefaultHost arama motoru URL’si üretmez.
    #[test]
    fn f53_default_host_plain_query_skips_search_providers() {
        let settings = ShellSettings {
            search_engine: SearchEngine::DefaultHost,
            ..Default::default()
        };
        let u = resolve_omnibox_input(&settings, "lertiva explorer").unwrap();
        let s = u.to_string();
        assert!(!s.contains("bing.com"));
        assert!(!s.contains("duckduckgo.com"));
        assert!(s.contains("lertiva"));
    }

    #[test]
    fn f53_default_host_dot_host_still_navigates() {
        let settings = ShellSettings {
            search_engine: SearchEngine::DefaultHost,
            ..Default::default()
        };
        let u = resolve_omnibox_input(&settings, "example.com").unwrap();
        assert!(u.to_string().contains("example.com"));
    }

    #[test]
    fn s18_startup_mode_default_restore() {
        let settings = ShellSettings::default();
        assert_eq!(settings.startup_mode, ShellStartupMode::RestoreLastSession);
    }

    #[test]
    fn shell_settings_performance_s5_defaults() {
        let s = ShellSettings::default();
        assert!(!s.memory_saver_enabled);
        assert!(s.preload_pages_enabled);
    }

    #[test]
    fn shell_settings_accessibility_s6_defaults() {
        let s = ShellSettings::default();
        assert!(s.enhanced_focus_rings_enabled);
        assert!(!s.force_reduced_motion);
    }

    #[test]
    fn shell_settings_languages_s4_defaults() {
        let s = ShellSettings::default();
        assert_eq!(s.ui_locale_preference, UiLocalePreference::MatchSystem);
        assert!(s.spellcheck_enabled);
    }

    #[test]
    fn shell_settings_autofill_s3_defaults() {
        let s = ShellSettings::default();
        assert!(s.autofill_enabled);
        assert!(s.offer_to_save_passwords);
        assert!(s.autofill_addresses);
        assert!(!s.autofill_payment_methods);
        let mut roundtrip = s.clone();
        roundtrip.autofill_enabled = false;
        roundtrip.autofill_payment_methods = true;
        let json = serde_json::to_string(&roundtrip).expect("serialize autofill");
        let parsed: ShellSettings = serde_json::from_str(&json).expect("deserialize autofill");
        assert!(!parsed.autofill_enabled);
        assert!(parsed.autofill_payment_methods);
    }

    #[test]
    fn shell_settings_privacy_s2_defaults() {
        let s = ShellSettings::default();
        assert_eq!(
            s.third_party_cookies_policy,
            ThirdPartyCookiesPolicy::BlockThirdParty,
        );
        assert!(!s.send_do_not_track);
        assert!(!s.clear_cookies_on_exit);
        let mut roundtrip = s.clone();
        roundtrip.send_do_not_track = true;
        roundtrip.third_party_cookies_policy = ThirdPartyCookiesPolicy::BlockAll;
        let json = serde_json::to_string(&roundtrip).expect("serialize privacy");
        let parsed: ShellSettings = serde_json::from_str(&json).expect("deserialize privacy");
        assert!(parsed.send_do_not_track);
        assert_eq!(
            parsed.third_party_cookies_policy,
            ThirdPartyCookiesPolicy::BlockAll,
        );
    }

    #[test]
    fn shell_settings_system_defaults_deserialize() {
        let defaults = ShellSettings::default();
        assert!(defaults.hardware_acceleration_enabled);
        assert!(defaults.continue_running_in_background);
        let json = serde_json::to_string(&ShellSettings {
            hardware_acceleration_enabled: false,
            continue_running_in_background: false,
            ..defaults
        })
        .expect("serialize settings");
        let parsed: ShellSettings = serde_json::from_str(&json).expect("deserialize settings");
        assert!(!parsed.hardware_acceleration_enabled);
        assert!(!parsed.continue_running_in_background);
    }

    #[test]
    fn s17_custom_download_dir() {
        std::env::remove_var("LERTIVAINT_DOWNLOADS");
        let settings = ShellSettings {
            download_directory: "/tmp/lertiva-custom-dl".into(),
            ..Default::default()
        };
        let p = settings.resolve_download_directory().unwrap();
        assert_eq!(p, PathBuf::from("/tmp/lertiva-custom-dl"));
    }
}
