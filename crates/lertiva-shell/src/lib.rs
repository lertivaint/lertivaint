//! Tab and omnibox state (UI-agnostic; Tauri/egui bind in Faz 2+).

mod bookmarks;
mod browsing_history;
mod closed_tabs;
mod cpf10_distribution_r1_macos_ui;
mod cpf10_intel_field_signoff;
mod cpf10r7_signoff;
mod cpf11_intel_field_signoff;
mod cpf11_lertiva_r1_macos_ui;
mod cpf11r7_signoff;
mod cpf12_intel_field_signoff;
mod cpf12_mobile_r1_macos_ui;
mod cpf12r7_signoff;
mod cpf4_a11y_advanced;
mod cpf4_bookmark_dnd;
mod cpf4_core_felt_w22;
mod cpf4_download_shelf;
mod cpf4_downloads_bookmarks_advanced;
mod cpf4_intel_field_signoff;
mod cpf4_multi_window_advanced;
mod cpf4_omnibox_advanced;
mod cpf4_session_advanced;
mod cpf4_settings_advanced;
mod cpf4_settings_tree_v2_signoff;
mod cpf4_shell_chrome_100;
mod cpf4_tab_advanced;
mod cpf4r0_daily;
mod cpf4r1_omnibox;
mod cpf4r2_tabs;
mod cpf4r3_session;
mod cpf4r4_profiles;
mod cpf4r5_ui;
mod cpf4r6_windows;
mod cpf4r7_signoff;
mod cpf5_intel_field_signoff;
mod cpf5_sandbox_r2_cef_helper;
mod cpf5_sandbox_r3_site_isolation;
mod cpf5_sandbox_r4_security_panel;
mod cpf5_sandbox_r5_seatbelt;
mod cpf5_sandbox_r6_program_signoff;
mod cpf5_sandbox_sf2_production;
mod cpf5_sandbox_sf3_linux_seccomp;
mod cpf5_sandbox_sf4_windows_job;
mod cpf5_sandbox_sf5_cef_helper_release;
mod cpf5_sandbox_sf6_field_100_signoff;
mod cpf5r0_sandbox;
mod cpf5r1_macos_sandbox;
mod cpf5r2_windows_sandbox;
mod cpf5r3_security_panel;
mod cpf5r4_sdl_release;
mod cpf5r7_signoff;
mod cpf6_intel_field_signoff;
mod cpf6_web_compat_r1_macos_ui;
mod cpf6_web_compat_r2_golden_field;
mod cpf6_web_compat_r3_wpt_field;
mod cpf6_web_compat_r4_golden_fifty_field;
mod cpf6_web_compat_r5_breakage_field;
mod cpf6_web_compat_r6_program_signoff;
mod cpf6_web_compat_wc2_production;
mod cpf6_web_compat_wc3_wpt_production;
mod cpf6_web_compat_wc4_golden_fifty_production;
mod cpf6_web_compat_wc5_breakage_production;
mod cpf6_web_compat_wc6_field_100_signoff;
mod cpf6r0_web_compat;
mod cpf6r1_golden_smoke;
mod cpf6r2_breakage_report;
mod cpf6r3_wpt_subset;
mod cpf6r4_golden_fifty;
mod cpf6r7_signoff;
mod cpf7_extensions_ex2_production;
mod cpf7_extensions_ex3_runtime_host_production;
mod cpf7_extensions_ex4_sideload_production;
mod cpf7_extensions_ex5_golden_green_production;
mod cpf7_extensions_ex6_field_100_signoff;
mod cpf7_extensions_r0_baseline;
mod cpf7_extensions_r1_macos_ui;
mod cpf7_extensions_r2_runtime_host_field;
mod cpf7_extensions_r3_sideload_field;
mod cpf7_extensions_r4_golden_green_field;
mod cpf7_extensions_r6_program_signoff;
mod cpf7_intel_field_signoff;
mod cpf7r0_reference_catalog;
mod cpf7r1_runtime_host;
mod cpf7r2_sideload_signature;
mod cpf7r3_golden_green;
mod cpf7r7_signoff;
mod cpf8_devtools_dt2_b11_production;
mod cpf8_devtools_dt3_e11_production;
mod cpf8_devtools_dt4_c11_production;
mod cpf8_devtools_dt5_production_gate;
mod cpf8_devtools_dt6_field_100_signoff;
mod cpf8_devtools_r0_baseline;
mod cpf8_devtools_r1_macos_ui;
mod cpf8_devtools_r2_b11_field;
mod cpf8_devtools_r3_e11_field;
mod cpf8_devtools_r4_c11_field;
mod cpf8_devtools_r5_production_gate_field;
mod cpf8_devtools_r6_program_signoff;
mod cpf8_intel_field_signoff;
mod cpf8r0_devtools_catalog;
mod cpf8r7_signoff;
mod cpf9_intel_field_signoff;
mod cpf9_sync_field_100_signoff;
mod cpf9_sync_r1_macos_ui;
mod cpf9_sync_sp2_b13_production;
mod cpf9_sync_sp3_pwa_production;
mod cpf9_sync_sp4_c13_production;
mod cpf9_sync_sp5_production_gate;
mod cpf9r7_signoff;
mod cpf_consumer_surface_program;
mod cpf_intel_field_program_signoff;
mod cpfc2program_signoff;
mod cpfprogramr7_signoff;
mod cpfshellb2programkapanis_signoff;
mod cpfshellc2programkapanis_signoff;
mod cpfshellchromeprogram_signoff;
mod cpfshellchromeprogramcomplete_signoff;
mod cpfshellprogramkapanis_signoff;
mod cpfshellrealcompetitorprogram_signoff;
mod downloads;
mod find;
mod intel_field_saha_suite;
mod omnibox_history;
mod search_dispatch_metrics;
mod search_eu_choice;
mod search_provider;
mod search_region_policy;
mod shell_intel_field_program_signoff;
mod shell_profiles;
mod shell_settings;
mod site_permissions;
mod site_zoom;
mod tab_groups;
mod tab_strip;

use downloads::sanitize_download_filename;
use find::{advance_find, apply_renderer_result, TabFindInPage};
use lertiva_bridge::{
    parse_lertiva_url, FindInPageResult, IntegrationHub, LertivaResponse, LertivaUrl,
    NavigationResult,
};
use tab_groups::{color_for_group_id, sanitize_group_label};

pub use bookmarks::{
    BookmarkBarItem, BookmarkBarStatus, BookmarkEntry, BookmarkFolderChild, BookmarkNode,
};
pub use browsing_history::BrowsingHistoryStatus;
pub use closed_tabs::{ClosedTabEntry, ClosedTabsStatus};
pub use cpf10_distribution_r1_macos_ui::{
    cpf10_distribution_r1_field_ready, cpf10_distribution_r1_macos_ui_status,
};
pub use cpf10_intel_field_signoff::{
    cpf10_intel_field_signoff_ready, cpf10_intel_field_signoff_status,
    Cpf10IntelFieldSignoffStatus, CPF10_INTEL_FIELD_CHAIN_CONTRACT,
    CPF10_INTEL_FIELD_SIGNOFF_CONTRACT,
};
pub use cpf10r7_signoff::{
    cpf10r7_competitor_contract_ready, cpf10r7_program_status, Cpf10R7ProgramStatus,
    CPF10R7_SIGNOFF_CONTRACT, CPF10R_PROGRAM_LAST_WAVE, CPF10R_PROGRAM_PHASES,
};
pub use cpf11_intel_field_signoff::{
    cpf11_intel_field_signoff_ready, cpf11_intel_field_signoff_status,
    Cpf11IntelFieldSignoffStatus, CPF11_INTEL_FIELD_CHAIN_CONTRACT,
    CPF11_INTEL_FIELD_SIGNOFF_CONTRACT,
};
pub use cpf11_lertiva_r1_macos_ui::{
    cpf11_lertiva_r1_field_ready, cpf11_lertiva_r1_macos_ui_status,
};
pub use cpf11r7_signoff::{
    cpf11r7_competitor_contract_ready, cpf11r7_program_status, Cpf11R7ProgramStatus,
    CPF11R7_SIGNOFF_CONTRACT, CPF11R_PROGRAM_LAST_WAVE, CPF11R_PROGRAM_PHASES,
};
pub use cpf12_intel_field_signoff::{
    cpf12_intel_field_signoff_ready, cpf12_intel_field_signoff_status,
    Cpf12IntelFieldSignoffStatus, CPF12_INTEL_FIELD_CHAIN_CONTRACT,
    CPF12_INTEL_FIELD_SIGNOFF_CONTRACT,
};
pub use cpf12_mobile_r1_macos_ui::{cpf12_mobile_r1_field_ready, cpf12_mobile_r1_macos_ui_status};
pub use cpf12r7_signoff::{
    cpf12r7_competitor_contract_ready, cpf12r7_program_status, Cpf12R7ProgramStatus,
    CPF12R7_SIGNOFF_CONTRACT, CPF12R_PROGRAM_LAST_WAVE, CPF12R_PROGRAM_PHASES,
};
pub use cpf4_a11y_advanced::{
    cpf4_a11y_advanced_status, cpf4_shell_chrome_100_w18_ready, wcag_shell_audit_static_ready,
    Cpf4A11yAdvancedStatus, CPF4_A11Y_ADVANCED_PARITY_STAMP, CPF4_A11Y_WCAG_CONTRACT,
    CPF4_SHELL_CHROME_100_W18_CONTRACT,
};
pub use cpf4_bookmark_dnd::{
    cpf4_bookmark_dnd_contract_ready, cpf4_bookmark_dnd_status, Cpf4BookmarkDndStatus,
    CPF4_BOOKMARK_FOLDER_DND_CONTRACT,
};
pub use cpf4_core_felt_w22::{
    cpf4_core_felt_w22_status, cpf4_shell_chrome_100_w22_ready, cpf4r0_golden_eight_percent,
    cpf4r0_golden_eight_stamp_valid, Cpf4CoreFeltW22Status, CHROME_A11Y_PLATFORM_MATRIX_STAMP,
    CHROME_OMNIBOX_LIVE_SEARCH_STAMP, CHROME_TAB_OVERFLOW_THUMBNAIL_STAMP,
    CPF4_CORE_FOUR_FELT_STAMP, CPF4_CORE_FOUR_MAC_SIGNOFF_STAMP, CPF4_GOLDEN_EIGHT_STAMP,
    CPF4_SHELL_CHROME_100_W22_CONTRACT,
};
pub use cpf4_download_shelf::{
    cpf4_download_shelf_contract_ready, cpf4_download_shelf_status, Cpf4DownloadShelfStatus,
    CPF4_DOWNLOAD_SHELF_CONTRACT,
};
pub use cpf4_downloads_bookmarks_advanced::{
    chrome_bookmark_bar_depth_ready, chrome_download_shelf_depth_ready,
    cpf4_downloads_bookmarks_advanced_status, cpf4_shell_chrome_100_w21_ready,
    Cpf4DownloadsBookmarksAdvancedStatus, CPF4_DOWNLOADS_BOOKMARKS_ADVANCED_PARITY_STAMP,
    CPF4_DOWNLOADS_BOOKMARKS_DEPTH_CONTRACT, CPF4_SHELL_CHROME_100_W21_CONTRACT,
};
pub use cpf4_intel_field_signoff::{
    cpf4_intel_field_signoff_ready, cpf4_intel_field_signoff_status, Cpf4IntelFieldSignoffStatus,
    CPF4_INTEL_FIELD_CHAIN_CONTRACT, CPF4_INTEL_FIELD_SIGNOFF_CONTRACT,
};
pub use cpf4_multi_window_advanced::{
    chrome_tab_between_windows_ready, chrome_window_preview_ready,
    cpf4_multi_window_advanced_status, cpf4_shell_chrome_100_w20_ready,
    Cpf4MultiWindowAdvancedStatus, CPF4_MULTI_WINDOW_ADVANCED_PARITY_STAMP,
    CPF4_MULTI_WINDOW_DEPTH_CONTRACT, CPF4_SHELL_CHROME_100_W20_CONTRACT,
};
pub use cpf4_omnibox_advanced::{
    build_suggestions_cpf4_omnibox_advanced, cpf4_omnibox_advanced_status,
    cpf4_shell_chrome_100_w16_ready, omnibox_sync_history_depth, Cpf4OmniboxAdvancedStatus,
    CPF4_OMNIBOX_ADVANCED_STAMP, CPF4_SHELL_CHROME_100_W16_CONTRACT,
};
pub use cpf4_session_advanced::{
    cpf4_session_advanced_status, cpf4_session_kill_restore_smoke_stamp_valid,
    cpf4_shell_chrome_100_w17_ready, kill_restore_roundtrip_verified, Cpf4SessionAdvancedStatus,
    CPF4_SESSION_ADVANCED_PARITY_STAMP, CPF4_SESSION_KILL_RESTORE_GOLDEN,
    CPF4_SESSION_KILL_RESTORE_STAMP, CPF4_SHELL_CHROME_100_W17_CONTRACT,
};
pub use cpf4_settings_advanced::{
    chrome_appearance_scale_ready, chrome_settings_tree_manifest_ready,
    chrome_sync_scale_settings_ready, cpf4_settings_advanced_status,
    cpf4_shell_chrome_100_w19_ready, Cpf4SettingsAdvancedStatus,
    CPF4_SETTINGS_ADVANCED_PARITY_STAMP, CPF4_SETTINGS_DEPTH_CONTRACT,
    CPF4_SHELL_CHROME_100_W19_CONTRACT,
};
pub use cpf4_settings_tree_v2_signoff::{
    cpf4_settings_tree_v2_program_ready, cpf4_settings_tree_v2_program_status,
    Cpf4SettingsTreeV2ProgramStatus, CPF4_SETTINGS_TREE_V2_PROGRAM_CONTRACT,
    CPF4_SETTINGS_TREE_V2_PROGRAM_LAST_WAVE,
};
pub use cpf4_shell_chrome_100::{
    cpf4_shell_chrome_100_program_ready, cpf4_shell_chrome_100_real_program_ready,
    cpf4_shell_chrome_100_w10_ready, cpf4_shell_chrome_100_w11_ready,
    cpf4_shell_chrome_100_w12_ready, cpf4_shell_chrome_100_w13_ready,
    cpf4_shell_chrome_100_w14_ready, cpf4_shell_chrome_100_w1_ready,
    cpf4_shell_chrome_100_w2_ready, cpf4_shell_chrome_100_w3_ready, cpf4_shell_chrome_100_w4_ready,
    cpf4_shell_chrome_100_w5_ready, cpf4_shell_chrome_100_w6_ready, cpf4_shell_chrome_100_w7_ready,
    cpf4_shell_chrome_100_w8_ready, cpf4_shell_chrome_100_w9_ready,
};
pub use cpf4_shell_chrome_100::{
    CPF4_SHELL_CHROME_100_EDGE_CASES, CPF4_SHELL_CHROME_100_FIELD_POLISH,
    CPF4_SHELL_CHROME_100_MULTI_WINDOW, CPF4_SHELL_CHROME_100_MULTI_WINDOW_GOLDEN,
    CPF4_SHELL_CHROME_100_OMNIBOX_ENTITY_CHIPS, CPF4_SHELL_CHROME_100_OMNIBOX_PATH_HIGHLIGHT,
    CPF4_SHELL_CHROME_100_PROFILES_HUB, CPF4_SHELL_CHROME_100_PROGRAM_STAMP,
    CPF4_SHELL_CHROME_100_REAL_PROGRAM_STAMP, CPF4_SHELL_CHROME_100_RUBRIC_TARGET,
    CPF4_SHELL_CHROME_100_SESSION_OPERATOR, CPF4_SHELL_CHROME_100_SETTINGS_DEPTH,
    CPF4_SHELL_CHROME_100_SHELL_MOTION, CPF4_SHELL_CHROME_100_TAB_CLOSE_HOVER,
    CPF4_SHELL_CHROME_100_TAB_REORDER_FEEDBACK, CPF4_SHELL_CHROME_100_UI_DEPTH,
    CPF4_SHELL_CHROME_100_W10_CONTRACT, CPF4_SHELL_CHROME_100_W11_CONTRACT,
    CPF4_SHELL_CHROME_100_W12_CONTRACT, CPF4_SHELL_CHROME_100_W13_CONTRACT,
    CPF4_SHELL_CHROME_100_W14_CONTRACT, CPF4_SHELL_CHROME_100_W1_CONTRACT,
    CPF4_SHELL_CHROME_100_W2_CONTRACT, CPF4_SHELL_CHROME_100_W3_CONTRACT,
    CPF4_SHELL_CHROME_100_W4_CONTRACT, CPF4_SHELL_CHROME_100_W5_CONTRACT,
    CPF4_SHELL_CHROME_100_W6_CONTRACT, CPF4_SHELL_CHROME_100_W7_CONTRACT,
    CPF4_SHELL_CHROME_100_W8_CONTRACT, CPF4_SHELL_CHROME_100_W9_CONTRACT,
    TOOLBAR_TRAILING_DESKTOP_MIN_PX,
};
pub use cpf4_tab_advanced::{
    cpf4_shell_chrome_100_w15_ready, location_suggests_tab_audio, TabWindowTransfer,
    CPF4_SHELL_CHROME_100_W15_CONTRACT, CPF4_TAB_ADVANCED_PARITY_STAMP,
};
pub use cpf4r0_daily::{
    cpf4r0_competitor_contract_ready, cpf4r0_daily_driver_status, cpf4r0_mac_smoke_stamp_path,
    Cpf4R0DailyDriverStatus, CPF4R0_DAILY_CONTRACT, CPF4R0_GOLDEN_FLOWS, CPF4R0_GOLDEN_FLOW_MIN,
    CPF4R0_MAC_SMOKE_STAMP,
};
pub use cpf4r1_omnibox::{
    build_suggestions_cpf4r1, classify_omnibox_input, cpf4r1_competitor_contract_ready,
    cpf4r1_omnibox_status, omnibox_input_mode_name, Cpf4R1OmniboxStatus, OmniboxInputMode,
    CPF4R1_OMNIBOX_CONTRACT,
};
pub use cpf4r2_tabs::{
    cpf4r2_competitor_contract_ready, cpf4r2_tabs_status, group_color_palette,
    visible_strip_tab_count, Cpf4R2TabsStatus, CPF4R2_TABS_CONTRACT, MIDDLE_CLICK_CLOSE_BUTTON,
    PIN_STRIP_HIDE_CLOSE,
};
pub use cpf4r3_session::{
    acknowledge_session_restore_prompt, arm_session_watchdog, cpf4r3_competitor_contract_ready,
    cpf4r3_session_status, cpf4r3_session_telemetry, mark_clean_session_end, session_dirty_armed,
    Cpf4R3SessionStatus, Cpf4R3SessionTelemetry, CPF4R3_SESSION_CONTRACT,
    CPF4R3_SESSION_TELEMETRY_CONTRACT,
};
pub use cpf4r4_profiles::{
    cpf4r4_competitor_contract_ready, cpf4r4_profiles_status, profile_persist_relative_suffix,
    Cpf4R4ProfilesStatus, CPF4R4_PROFILES_CONTRACT,
};
pub use cpf4r5_ui::{
    cpf4r5_competitor_contract_ready, cpf4r5_ui_status, Cpf4R5UiStatus, ACTIVE_TAB_SURFACE_TOKEN,
    CPF4R5_UI_CONTRACT, OMNIBOX_FOCUS_SELECT_URL, SIDE_PANEL_SCRIM_ELEMENT_ID,
    TAB_CLOSE_HOVER_REVEAL, TOOLBAR_DENSITY_TOKEN,
};
pub use cpf4r6_windows::{
    cpf4r6_competitor_contract_ready, cpf4r6_windows_status, is_secondary_window_label,
    next_secondary_window_label, Cpf4R6WindowsStatus, CPF4R6_MAX_SHELL_WINDOWS,
    CPF4R6_WINDOWS_CONTRACT, NEW_WINDOW_CHORD, PRIMARY_WINDOW_LABEL, SECONDARY_WINDOW_LABEL_PREFIX,
};
pub use cpf4r7_signoff::{
    cpf4r7_competitor_contract_ready, cpf4r7_program_status, Cpf4R7ProgramStatus,
    CPF4R7_SIGNOFF_CONTRACT, CPF4R_PROGRAM_LAST_WAVE, CPF4R_PROGRAM_PHASES,
};
pub use cpf5_intel_field_signoff::{
    cpf5_intel_field_signoff_ready, cpf5_intel_field_signoff_status, Cpf5IntelFieldSignoffStatus,
    CPF5_INTEL_FIELD_CHAIN_CONTRACT, CPF5_INTEL_FIELD_SIGNOFF_CONTRACT,
};
pub use cpf5_sandbox_r2_cef_helper::{
    cpf5_sandbox_r2_cef_helper_field_ready, cpf5_sandbox_r2_cef_helper_status,
    Cpf5SandboxR2CefHelperStatus, CPF5_SANDBOX_R2_CEF_FIELD_CONTRACT,
};
pub use cpf5_sandbox_r3_site_isolation::{
    cpf5_sandbox_r3_site_isolation_field_ready, cpf5_sandbox_r3_site_isolation_status,
    Cpf5SandboxR3SiteIsolationStatus, CPF5_SANDBOX_R3_MIN_ACTIVE_SITE_SLOTS,
    CPF5_SANDBOX_R3_SITE_FIELD_CONTRACT,
};
pub use cpf5_sandbox_r4_security_panel::{
    cpf5_sandbox_r4_security_panel_field_ready, cpf5_sandbox_r4_security_panel_status,
    Cpf5SandboxR4SecurityPanelStatus, CPF5_SANDBOX_R4_SECURITY_FIELD_CONTRACT,
};
pub use cpf5_sandbox_r5_seatbelt::{
    cpf5_sandbox_r5_seatbelt_field_ready, cpf5_sandbox_r5_seatbelt_status,
    Cpf5SandboxR5SeatbeltStatus, CPF5_SANDBOX_R5_SEATBELT_FIELD_CONTRACT, CPF5_SEATBELT_OPTIN_ENV,
};
pub use cpf5_sandbox_r6_program_signoff::{
    cpf5_sandbox_r6_program_field_ready, cpf5_sandbox_r6_program_status,
    Cpf5SandboxR6ProgramStatus, CPF5_SANDBOX_PROGRAM_FIELD_PHASES,
    CPF5_SANDBOX_R6_PROGRAM_CONTRACT,
};
pub use cpf5_sandbox_sf2_production::{
    cpf5_sandbox_sf2_production_ready, cpf5_sandbox_sf2_production_status,
    Cpf5SandboxSf2ProductionStatus, CPF5_PRODUCTION_SANDBOX_PREF_ENV,
    CPF5_SANDBOX_SF2_PRODUCTION_CONTRACT,
};
pub use cpf5_sandbox_sf3_linux_seccomp::{
    cpf5_sandbox_sf3_linux_seccomp_ready, cpf5_sandbox_sf3_linux_seccomp_status,
    Cpf5SandboxSf3LinuxSeccompStatus, CPF5_SANDBOX_SF3_LINUX_SECCOMP_CONTRACT,
};
pub use cpf5_sandbox_sf4_windows_job::{
    cpf5_sandbox_sf4_windows_job_ready, cpf5_sandbox_sf4_windows_job_status,
    Cpf5SandboxSf4WindowsJobStatus, CPF5_SANDBOX_SF4_WINDOWS_JOB_CONTRACT,
};
pub use cpf5_sandbox_sf5_cef_helper_release::{
    cef_subprocess_helper_release_blocker_active, cpf5_sandbox_sf5_cef_release_ready,
    cpf5_sandbox_sf5_cef_release_status, Cpf5SandboxSf5CefReleaseStatus,
    CEF_SUBPROCESS_HELPER_RELEASE_BLOCKER_ENV, CPF5_SANDBOX_SF5_CEF_RELEASE_CONTRACT,
};
pub use cpf5_sandbox_sf6_field_100_signoff::{
    cpf5_sandbox_sf6_field_100_ready, cpf5_sandbox_sf6_field_100_status,
    Cpf5SandboxSf6Field100Status, CPF5_SANDBOX_FIELD_100_SIGNOFF_CONTRACT,
};
pub use cpf5r0_sandbox::{
    cpf5r0_competitor_contract_ready, cpf5r0_sandbox_status, Cpf5R0SandboxStatus,
    CPF5R0_LINUX_MATRIX_ROW_COUNT, CPF5R0_SANDBOX_CONTRACT,
};
pub use cpf5r1_macos_sandbox::{
    cpf5r1_competitor_contract_ready, cpf5r1_macos_sandbox_status, Cpf5R1MacosSandboxStatus,
    CEF_SUBPROCESS_BINARY, CEF_SUBPROCESS_ENV, CPF5R1_MACOS_SANDBOX_CONTRACT,
};
pub use cpf5r2_windows_sandbox::{
    cpf5r2_competitor_contract_ready, cpf5r2_windows_sandbox_status, Cpf5R2WindowsSandboxStatus,
    CPF5R2_WINDOWS_SANDBOX_CONTRACT,
};
pub use cpf5r3_security_panel::{
    cpf5r3_competitor_contract_ready, cpf5r3_security_panel_status, Cpf5R3SecurityPanelStatus,
    CPF5R3_SECURITY_PANEL_CONTRACT,
};
pub use cpf5r4_sdl_release::{
    cpf5r4_competitor_contract_ready, cpf5r4_sdl_release_status, Cpf5R4SdlReleaseStatus,
    CPF5R4_SDL_RELEASE_CONTRACT,
};
pub use cpf5r7_signoff::{
    cpf5r7_competitor_contract_ready, cpf5r7_program_status, Cpf5R7ProgramStatus,
    CPF5R7_SIGNOFF_CONTRACT, CPF5R_PROGRAM_LAST_WAVE, CPF5R_PROGRAM_PHASES,
};
pub use cpf6_intel_field_signoff::{
    cpf6_intel_field_signoff_ready, cpf6_intel_field_signoff_status, Cpf6IntelFieldSignoffStatus,
    CPF6_INTEL_FIELD_CHAIN_CONTRACT, CPF6_INTEL_FIELD_SIGNOFF_CONTRACT,
};
pub use cpf6_web_compat_r1_macos_ui::{
    cpf6_web_compat_r1_field_ready, cpf6_web_compat_r1_macos_ui_status,
    Cpf6WebCompatR1MacosUiStatus, CPF6_WEB_COMPAT_R1_FIELD_CONTRACT,
};
pub use cpf6_web_compat_r2_golden_field::{
    cpf6_web_compat_r2_golden_field_ready, cpf6_web_compat_r2_golden_field_status,
    Cpf6WebCompatR2GoldenFieldStatus, CPF6_GOLDEN_FIELD_DEFAULT_LIMIT,
    CPF6_WEB_COMPAT_R2_GOLDEN_FIELD_CONTRACT,
};
pub use cpf6_web_compat_r3_wpt_field::{
    cpf6_web_compat_r3_wpt_field_ready, cpf6_web_compat_r3_wpt_field_status,
    Cpf6WebCompatR3WptFieldStatus, CPF6_WEB_COMPAT_R3_WPT_FIELD_CONTRACT,
    CPF6_WPT_FIELD_DEFAULT_LIMIT,
};
pub use cpf6_web_compat_r4_golden_fifty_field::{
    cpf6_web_compat_r4_golden_fifty_field_ready, cpf6_web_compat_r4_golden_fifty_field_status,
    Cpf6WebCompatR4GoldenFiftyFieldStatus, CPF6_GOLDEN_FIFTY_FIELD_DEFAULT_LIMIT,
    CPF6_WEB_COMPAT_R4_GOLDEN_FIFTY_FIELD_CONTRACT,
};
pub use cpf6_web_compat_r5_breakage_field::{
    cpf6_web_compat_r5_breakage_field_ready, cpf6_web_compat_r5_breakage_field_status,
    Cpf6WebCompatR5BreakageFieldStatus, CPF6_WEB_COMPAT_R5_BREAKAGE_FIELD_CONTRACT,
};
pub use cpf6_web_compat_r6_program_signoff::{
    cpf6_web_compat_r6_program_field_ready, cpf6_web_compat_r6_program_status,
    Cpf6WebCompatR6ProgramStatus, CPF6_WEB_COMPAT_PROGRAM_FIELD_PHASES,
    CPF6_WEB_COMPAT_R6_PROGRAM_CONTRACT,
};
pub use cpf6_web_compat_wc2_production::{
    cpf6_web_compat_wc2_production_ready, cpf6_web_compat_wc2_production_status,
    Cpf6WebCompatWc2ProductionStatus, CPF6_PRODUCTION_WEB_COMPAT_PREF_ENV,
    CPF6_WEB_COMPAT_WC2_PRODUCTION_CONTRACT,
};
pub use cpf6_web_compat_wc3_wpt_production::{
    cpf6_web_compat_wc3_wpt_production_ready, cpf6_web_compat_wc3_wpt_production_status,
    Cpf6WebCompatWc3WptProductionStatus, CPF6_WEB_COMPAT_WC3_WPT_PRODUCTION_CONTRACT,
    CPF6_WPT_FIELD_FULL_LIMIT_ENV,
};
pub use cpf6_web_compat_wc4_golden_fifty_production::{
    cpf6_web_compat_wc4_golden_fifty_production_ready,
    cpf6_web_compat_wc4_golden_fifty_production_status,
    Cpf6WebCompatWc4GoldenFiftyProductionStatus, CPF6_GOLDEN_FIFTY_FIELD_FULL_LIMIT_ENV,
    CPF6_WEB_COMPAT_WC4_GOLDEN_FIFTY_PRODUCTION_CONTRACT,
};
pub use cpf6_web_compat_wc5_breakage_production::{
    cpf6_web_compat_wc5_breakage_production_ready, cpf6_web_compat_wc5_breakage_production_status,
    Cpf6WebCompatWc5BreakageProductionStatus, CPF6_BREAKAGE_FIXTURE_ID_ENV,
    CPF6_BREAKAGE_REGRESSION_URL_ENV, CPF6_WEB_COMPAT_WC5_BREAKAGE_PRODUCTION_CONTRACT,
};
pub use cpf6_web_compat_wc6_field_100_signoff::{
    cpf6_web_compat_wc6_field_100_ready, cpf6_web_compat_wc6_field_100_status,
    Cpf6WebCompatWc6Field100Status, CPF6_WEB_COMPAT_FIELD_100_SIGNOFF_CONTRACT,
};
pub use cpf6r0_web_compat::{
    cpf6r0_competitor_contract_ready, cpf6r0_web_compat_status, Cpf6R0WebCompatStatus,
    CPF6R0_WEB_COMPAT_CONTRACT,
};
pub use cpf6r1_golden_smoke::{
    cpf6r1_competitor_contract_ready, cpf6r1_golden_smoke_status, Cpf6R1GoldenSmokeStatus,
    CPF6R1_GOLDEN_SMOKE_CONTRACT,
};
pub use cpf6r2_breakage_report::{
    cpf6r2_breakage_report_status, cpf6r2_competitor_contract_ready, Cpf6R2BreakageReportStatus,
    CPF6R2_BREAKAGE_REPORT_CONTRACT, CPF6R2_BREAKAGE_REPORT_URL,
};
pub use cpf6r3_wpt_subset::{
    cpf6r3_competitor_contract_ready, cpf6r3_wpt_subset_status, Cpf6R3WptSubsetStatus,
    CPF6R3_WPT_SUBSET_CONTRACT,
};
pub use cpf6r4_golden_fifty::{
    cpf6r4_competitor_contract_ready, cpf6r4_golden_fifty_status, Cpf6R4GoldenFiftyStatus,
    CPF6R4_GOLDEN_FIFTY_CONTRACT,
};
pub use cpf6r7_signoff::{
    cpf6r7_competitor_contract_ready, cpf6r7_program_status, Cpf6R7ProgramStatus,
    CPF6R7_SIGNOFF_CONTRACT, CPF6R_PROGRAM_LAST_WAVE, CPF6R_PROGRAM_PHASES,
};
pub use cpf7_extensions_ex2_production::{
    cpf7_extensions_ex2_production_ready, cpf7_extensions_ex2_production_status,
    Cpf7ExtensionsEx2ProductionStatus, CPF7_EXTENSIONS_EX2_PRODUCTION_CONTRACT,
    CPF7_PRODUCTION_EXTENSIONS_PREF_ENV,
};
pub use cpf7_extensions_ex3_runtime_host_production::{
    cpf7_extensions_ex3_runtime_host_production_ready,
    cpf7_extensions_ex3_runtime_host_production_status,
    Cpf7ExtensionsEx3RuntimeHostProductionStatus,
    CPF7_EXTENSIONS_EX3_RUNTIME_HOST_PRODUCTION_CONTRACT,
    CPF7_RUNTIME_HOST_FIELD_PRODUCT_SMOKE_ENV,
};
pub use cpf7_extensions_ex4_sideload_production::{
    cpf7_extensions_ex4_sideload_production_ready, cpf7_extensions_ex4_sideload_production_status,
    Cpf7ExtensionsEx4SideloadProductionStatus, CPF7_EXTENSIONS_EX4_SIDELOAD_PRODUCTION_CONTRACT,
    CPF7_SIDELOAD_EXTENSION_ID_ENV, CPF7_SIDELOAD_FIELD_RULES_DIGEST_ENV,
    CPF7_SIDELOAD_RULES_SHA256_ENV,
};
pub use cpf7_extensions_ex5_golden_green_production::{
    cpf7_extensions_ex5_golden_green_production_ready,
    cpf7_extensions_ex5_golden_green_production_status,
    Cpf7ExtensionsEx5GoldenGreenProductionStatus,
    CPF7_EXTENSIONS_EX5_GOLDEN_GREEN_PRODUCTION_CONTRACT, CPF7_GOLDEN_GREEN_FIELD_FULL_LIMIT_ENV,
    CPF7_GOLDEN_GREEN_FIELD_ID_LIMIT_ENV,
};
pub use cpf7_extensions_ex6_field_100_signoff::{
    cpf7_extensions_ex6_field_100_ready, cpf7_extensions_ex6_field_100_status,
    Cpf7ExtensionsEx6Field100Status, CPF7_EXTENSIONS_FIELD_100_SIGNOFF_CONTRACT,
};
pub use cpf7_extensions_r0_baseline::{
    cpf7_extensions_r0_baseline_gate_ready, cpf7_extensions_r0_baseline_status,
    Cpf7ExtensionsR0BaselineStatus, CPF7_EXTENSIONS_BASELINE_CONTRACT,
    CPF7_EXTENSIONS_R0_BASELINE_CONTRACT,
};
pub use cpf7_extensions_r1_macos_ui::{
    cpf7_extensions_r1_field_ready, cpf7_extensions_r1_macos_ui_status,
    Cpf7ExtensionsR1MacosUiStatus, CPF7_EXTENSIONS_R1_FIELD_CONTRACT,
};
pub use cpf7_extensions_r2_runtime_host_field::{
    cpf7_extensions_r2_runtime_host_field_ready, cpf7_extensions_r2_runtime_host_field_status,
    Cpf7ExtensionsR2RuntimeHostFieldStatus, CPF7_EXTENSIONS_R2_RUNTIME_HOST_FIELD_CONTRACT,
};
pub use cpf7_extensions_r3_sideload_field::{
    cpf7_extensions_r3_sideload_field_ready, cpf7_extensions_r3_sideload_field_status,
    Cpf7ExtensionsR3SideloadFieldStatus, CPF7_EXTENSIONS_R3_SIDELOAD_FIELD_CONTRACT,
};
pub use cpf7_extensions_r4_golden_green_field::{
    cpf7_extensions_r4_golden_green_field_ready, cpf7_extensions_r4_golden_green_field_status,
    Cpf7ExtensionsR4GoldenGreenFieldStatus, CPF7_EXTENSIONS_R4_GOLDEN_GREEN_FIELD_CONTRACT,
};
pub use cpf7_extensions_r6_program_signoff::{
    cpf7_extensions_r6_program_field_ready, cpf7_extensions_r6_program_status,
    Cpf7ExtensionsR6ProgramStatus, CPF7_EXTENSIONS_PROGRAM_FIELD_PHASES,
    CPF7_EXTENSIONS_R6_PROGRAM_CONTRACT,
};
pub use cpf7_intel_field_signoff::{
    cpf7_intel_field_signoff_ready, cpf7_intel_field_signoff_status, Cpf7IntelFieldSignoffStatus,
    CPF7_INTEL_FIELD_CHAIN_CONTRACT, CPF7_INTEL_FIELD_SIGNOFF_CONTRACT,
};
pub use cpf7r0_reference_catalog::{
    cpf7r0_competitor_contract_ready, cpf7r0_reference_catalog_status,
    Cpf7R0ReferenceCatalogStatus, CPF7R0_REFERENCE_CATALOG_CONTRACT,
};
pub use cpf7r1_runtime_host::{
    cpf7r1_competitor_contract_ready, cpf7r1_runtime_host_status, Cpf7R1RuntimeHostStatus,
    CPF7R1_RUNTIME_HOST_CONTRACT,
};
pub use cpf7r2_sideload_signature::{
    cpf7r2_competitor_contract_ready, cpf7r2_sideload_signature_status,
    Cpf7R2SideloadSignatureStatus, CPF7R2_SIDELOAD_ISSUE_TEMPLATE, CPF7R2_SIDELOAD_REPORT_URL,
    CPF7R2_SIDELOAD_SIGNATURE_CONTRACT,
};
pub use cpf7r3_golden_green::{
    cpf7r3_competitor_contract_ready, cpf7r3_golden_green_status, Cpf7R3GoldenGreenStatus,
    CPF7R3_GOLDEN_GREEN_CONTRACT,
};
pub use cpf7r7_signoff::{
    cpf7r7_competitor_contract_ready, cpf7r7_program_status, Cpf7R7ProgramStatus,
    CPF7R7_SIGNOFF_CONTRACT, CPF7R_PROGRAM_LAST_WAVE, CPF7R_PROGRAM_PHASES,
};
pub use cpf8_devtools_dt2_b11_production::{
    cpf8_devtools_dt2_b11_production_ready, cpf8_devtools_dt2_b11_production_status,
    Cpf8DevToolsDt2B11ProductionStatus, CPF8_B11_FIELD_PRODUCT_SMOKE_ENV,
    CPF8_DEVTOOLS_DT2_B11_PRODUCTION_CONTRACT,
};
pub use cpf8_devtools_dt3_e11_production::{
    cpf8_devtools_dt3_e11_production_ready, cpf8_devtools_dt3_e11_production_status,
    Cpf8DevToolsDt3E11ProductionStatus, CPF8_DEVTOOLS_DT3_E11_PRODUCTION_CONTRACT,
    CPF8_E11_FIELD_INSPECT_FULL_ENV,
};
pub use cpf8_devtools_dt4_c11_production::{
    cpf8_devtools_dt4_c11_production_ready, cpf8_devtools_dt4_c11_production_status,
    Cpf8DevToolsDt4C11ProductionStatus, CPF8_C11_FIELD_COMPETITOR_FULL_ENV,
    CPF8_DEVTOOLS_DT4_C11_PRODUCTION_CONTRACT,
};
pub use cpf8_devtools_dt5_production_gate::{
    cpf8_devtools_dt5_production_gate_ready, cpf8_devtools_dt5_production_gate_status,
    Cpf8DevToolsDt5ProductionGateStatus, CPF8_DEVTOOLS_DT5_PRODUCTION_GATE_CONTRACT,
    CPF8_PRODUCTION_GATE_FIELD_FULL_ENV,
};
pub use cpf8_devtools_dt6_field_100_signoff::{
    cpf8_devtools_dt6_field_100_ready, cpf8_devtools_dt6_field_100_status,
    Cpf8DevToolsDt6Field100Status, CPF8_DEVTOOLS_FIELD_100_SIGNOFF_CONTRACT,
};
pub use cpf8_devtools_r0_baseline::{
    cpf8_devtools_r0_baseline_gate_ready, cpf8_devtools_r0_baseline_status,
    Cpf8DevToolsR0BaselineStatus, CPF8_DEVTOOLS_BASELINE_CONTRACT,
    CPF8_DEVTOOLS_R0_BASELINE_CONTRACT,
};
pub use cpf8_devtools_r1_macos_ui::{
    cpf8_devtools_r1_field_ready, cpf8_devtools_r1_macos_ui_status, Cpf8DevToolsR1MacosUiStatus,
    CPF8_DEVTOOLS_R1_FIELD_CONTRACT,
};
pub use cpf8_devtools_r2_b11_field::{
    cpf8_devtools_r2_b11_field_ready, cpf8_devtools_r2_b11_field_status,
    Cpf8DevToolsR2B11FieldStatus, CPF8_DEVTOOLS_R2_B11_FIELD_CONTRACT,
};
pub use cpf8_devtools_r3_e11_field::{
    cpf8_devtools_r3_e11_field_ready, cpf8_devtools_r3_e11_field_status,
    Cpf8DevToolsR3E11FieldStatus, CPF8_DEVTOOLS_R3_E11_FIELD_CONTRACT,
};
pub use cpf8_devtools_r4_c11_field::{
    cpf8_devtools_r4_c11_field_ready, cpf8_devtools_r4_c11_field_status,
    Cpf8DevToolsR4C11FieldStatus, CPF8_DEVTOOLS_R4_C11_FIELD_CONTRACT,
};
pub use cpf8_devtools_r5_production_gate_field::{
    cpf8_devtools_r5_production_gate_field_ready, cpf8_devtools_r5_production_gate_field_status,
    Cpf8DevToolsR5ProductionGateFieldStatus, CPF8_DEVTOOLS_R5_PRODUCTION_GATE_FIELD_CONTRACT,
    CPF8_DEVTOOLS_STRICT_ENV,
};
pub use cpf8_devtools_r6_program_signoff::{
    cpf8_devtools_r6_program_field_ready, cpf8_devtools_r6_program_status,
    Cpf8DevToolsR6ProgramStatus, CPF8_DEVTOOLS_PROGRAM_FIELD_PHASES,
    CPF8_DEVTOOLS_R6_PROGRAM_CONTRACT,
};
pub use cpf8_intel_field_signoff::{
    cpf8_intel_field_signoff_ready, cpf8_intel_field_signoff_status, Cpf8IntelFieldSignoffStatus,
    CPF8_INTEL_FIELD_CHAIN_CONTRACT, CPF8_INTEL_FIELD_SIGNOFF_CONTRACT,
};
pub use cpf8r0_devtools_catalog::{
    cpf8r0_competitor_contract_ready, cpf8r0_devtools_catalog_status, Cpf8R0DevToolsCatalogStatus,
    CPF8R0_DEVTOOLS_CATALOG_CONTRACT,
};
pub use cpf8r7_signoff::{
    cpf8r7_competitor_contract_ready, cpf8r7_program_status, Cpf8R7ProgramStatus,
    CPF8R7_SIGNOFF_CONTRACT, CPF8R_PROGRAM_LAST_WAVE, CPF8R_PROGRAM_PHASES,
};
pub use cpf9_intel_field_signoff::{
    cpf9_intel_field_signoff_ready, cpf9_intel_field_signoff_status, Cpf9IntelFieldSignoffStatus,
    CPF9_INTEL_FIELD_CHAIN_CONTRACT, CPF9_INTEL_FIELD_SIGNOFF_CONTRACT,
};
pub use cpf9_sync_field_100_signoff::{
    cpf9_sync_field_100_signoff_ready, cpf9_sync_field_100_signoff_status,
    Cpf9SyncField100SignoffStatus, CPF9_SYNC_FIELD_100_SIGNOFF_CONTRACT,
};
pub use cpf9_sync_r1_macos_ui::{cpf9_sync_r1_field_ready, cpf9_sync_r1_macos_ui_status};
pub use cpf9_sync_sp2_b13_production::{
    cpf9_sync_sp2_b13_production_ready, cpf9_sync_sp2_b13_production_status,
    Cpf9SyncSp2B13ProductionStatus, CPF9_SYNC_SP2_B13_PRODUCTION_CONTRACT,
};
pub use cpf9_sync_sp3_pwa_production::{
    cpf9_sync_sp3_pwa_production_ready, cpf9_sync_sp3_pwa_production_status,
    Cpf9SyncSp3PwaProductionStatus, CPF9_SYNC_SP3_PWA_PRODUCTION_CONTRACT,
};
pub use cpf9_sync_sp4_c13_production::{
    cpf9_sync_sp4_c13_production_ready, cpf9_sync_sp4_c13_production_status,
    Cpf9SyncSp4C13ProductionStatus, CPF9_SYNC_SP4_C13_PRODUCTION_CONTRACT,
};
pub use cpf9_sync_sp5_production_gate::{
    cpf9_sync_sp5_production_gate_ready, cpf9_sync_sp5_production_gate_status,
    Cpf9SyncSp5ProductionGateStatus, CPF9_SYNC_SP5_PRODUCTION_GATE_CONTRACT,
};
pub use cpf9r7_signoff::{
    cpf9r7_competitor_contract_ready, cpf9r7_program_status, Cpf9R7ProgramStatus,
    CPF9R7_SIGNOFF_CONTRACT, CPF9R_PROGRAM_LAST_WAVE, CPF9R_PROGRAM_PHASES,
};
pub use cpf_consumer_surface_program::{
    cpf_consumer_surface_program_ready, cpf_consumer_surface_program_status,
    CpfConsumerSurfaceProgramStatus, CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT,
};
pub use cpf_intel_field_program_signoff::{
    cpf_intel_field_program_signoff_ready, cpf_intel_field_program_signoff_status,
    CpfIntelFieldProgramSignoffStatus, CPF_INTEL_FIELD_PROGRAM_CHAIN_CONTRACT,
    CPF_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT,
};
pub use cpfc2program_signoff::{
    cpfc2program_competitor_contract_ready, cpfc2program_program_status, CpfC2ProgramStatus,
    CPFC2PROGRAM_SIGNOFF_CONTRACT, CPF_C2_PROGRAM_LAST_WAVE,
};
pub use cpfprogramr7_signoff::{
    cpfprogramr7_competitor_contract_ready, cpfprogramr7_program_status, CpfProgramR7Status,
    CPFPROGRAMR7_SIGNOFF_CONTRACT, CPF_PROGRAM_R7_LAST_WAVE, CPF_PROGRAM_R7_TARGETS,
};
pub use cpfshellb2programkapanis_signoff::{
    cpfshellb2programkapanis_competitor_contract_ready, cpfshellb2programkapanis_program_status,
    CpfShellB2ProgramKapanisStatus, CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT,
    CPF_SHELL_B2_PROGRAM_KAPANIS_LAST_WAVE,
};
pub use cpfshellc2programkapanis_signoff::{
    cpfshellc2programkapanis_competitor_contract_ready, cpfshellc2programkapanis_program_status,
    CpfShellC2ProgramKapanisStatus, CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT,
    CPF_SHELL_C2_PROGRAM_KAPANIS_LAST_WAVE,
};
pub use cpfshellchromeprogram_signoff::{
    cpfshellchromeprogram_competitor_contract_ready, cpfshellchromeprogram_program_status,
    CpfShellChromeProgramStatus, CPFSHELLCHROMEPROGRAM_SIGNOFF_CONTRACT,
    CPF_SHELL_CHROME_PROGRAM_LAST_WAVE,
};
pub use cpfshellchromeprogramcomplete_signoff::{
    cpfshellchromeprogramcomplete_competitor_contract_ready,
    cpfshellchromeprogramcomplete_program_status, CpfShellChromeProgramCompleteStatus,
    CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT, CPF_SHELL_CHROME_PROGRAM_COMPLETE_LAST_WAVE,
};
pub use cpfshellprogramkapanis_signoff::{
    cpfshellprogramkapanis_competitor_contract_ready, cpfshellprogramkapanis_program_status,
    CpfShellProgramKapanisStatus, CPFSHELLPROGRAMKAPANIS_SIGNOFF_CONTRACT,
    CPF_SHELL_PROGRAM_KAPANIS_LAST_WAVE,
};
pub use cpfshellrealcompetitorprogram_signoff::{
    cpfshellrealcompetitorprogram_competitor_contract_ready,
    cpfshellrealcompetitorprogram_program_status, CpfShellRealCompetitorProgramStatus,
    CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT, CPF_SHELL_REAL_COMPETITOR_PROGRAM_LAST_WAVE,
};
pub use downloads::{unique_path_in_directory, DownloadItem, DownloadShelfStatus, DownloadState};
pub use find::FindInPageStatus;
pub use intel_field_saha_suite::{
    intel_field_saha_suite_ready, intel_field_saha_suite_status, IntelFieldSahaSuiteStatus,
    INTEL_FIELD_SAHA_SUITE_CONTRACT,
};
use lertiva_core::perf_budget::MAX_TABS_DEFAULT;
use lertiva_net::{parse_url, Scheme, Url};
pub use omnibox_history::{
    OmniboxHistoryEntry, OmniboxSuggestion, OmniboxSuggestionSource, OmniboxSuggestions,
};
pub use search_dispatch_metrics::{
    export_metrics_csv, list_metric_day_files, load_day_metrics, metrics_dir,
    prune_metrics_older_than, record_dispatch_event, region_iso_for_metrics, utc_day_string_now,
    SearchDispatchEvent, ENV_METRICS_DAY_UTC, ENV_REGION_ISO, ENV_SEARCH_METRICS_DIR,
    ENV_SEARCH_METRICS_DISABLED, METRICS_RETENTION_DAYS, SEARCH_DISPATCH_METRICS_CONTRACT,
};
pub use search_eu_choice::{
    apply_eu_search_choice, eu_search_choice_required, eu_search_choice_status,
    EuSearchChoiceStatus, SEARCH_EU_CHOICE_CONTRACT,
};
pub use search_provider::{
    bing_partner_pc_from_env, build_search_url, build_search_url_for_surface,
    evaluate_search_provider_status, evaluate_search_revenue_mode, record_search_dispatch,
    search_dispatch_count, search_dispatch_surface_from_str, search_revenue_enabled_from_env,
    SearchDispatchSurface, SearchProviderStatus, SearchRevenueMode, ENV_BING_PARTNER_PC,
    ENV_SEARCH_DISPATCH_DAILY_CAP, ENV_SEARCH_REVENUE_ENABLED,
    SEARCH_PROVIDER_BING_PIPELINE_CONTRACT, SEARCH_PROVIDER_REVENUE_CONTRACT,
};
pub use search_region_policy::{
    effective_default_search_engine, is_eu_jurisdiction, policy_for_iso,
    search_engine_allowed_in_region, search_region_policy_from_env, SearchRegionPolicy,
    SEARCH_REGION_POLICY_CONTRACT,
};
use serde::{Deserialize, Serialize};
pub use shell_intel_field_program_signoff::{
    shell_intel_field_program_signoff_ready, shell_intel_field_program_signoff_status,
    ShellIntelFieldProgramSignoffStatus, SHELL_INTEL_FIELD_PROGRAM_CHAIN_CONTRACT,
    SHELL_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT,
};
pub use shell_profiles::{
    profile_data_dir, profile_insight, profile_insight_live, resolve_startup_profile_id,
    sanitize_profile_color, sanitize_profile_id, write_profile_export_bundle, ShellProfileEntry,
    ShellProfileExportBundle, ShellProfileInsight, ShellProfileRegistry, ShellProfilesStatus,
    DEFAULT_PROFILE_ID, PROFILE_ACCENT_COLORS, PROFILE_BUNDLE_CONTRACT,
};
pub use shell_settings::{
    default_search_engine_for_release_channel, is_product_downloads_url, is_product_fluidity_url,
    is_product_history_url, is_product_newtab_url, is_product_permissions_url,
    is_shell_embedded_page_url, resolve_omnibox_input, resolve_omnibox_input_preview,
    resolve_omnibox_input_surface, resolve_omnibox_suggestion_url, SearchEngine, ShellSettings,
    ShellStartupMode, PRODUCT_DOWNLOADS_HOME, PRODUCT_FLUIDITY_HOME, PRODUCT_NEWTAB_HOME,
};
pub use site_permissions::{
    SitePermissionDecision, SitePermissionKind, SitePermissionRow, SitePermissionsPanelStatus,
    SitePermissionsStore,
};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
pub use tab_groups::{TabGroup, TabGroupView, TabGroupsStatus};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TabKind {
    Web(Url),
    Lertiva {
        link: LertivaUrl,
        preview_json: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct TabRenderMeta {
    /// UD2.5 — renderer’dan gelen belge başlığı (sekme etiketi).
    pub document_title: String,
    pub paint_backend: String,
    pub cef_api_hash: Option<i32>,
    pub renderer_id: u32,
    pub frame_width: u32,
    pub frame_height: u32,
    pub osr_pixel_format: String,
    pub osr_byte_len: u64,
    pub osr_checksum_hex: String,
    pub osr_preview_width: u32,
    pub osr_preview_height: u32,
    pub osr_preview_bgra_base64: String,
    pub osr_full_shm_path: Option<String>,
    pub osr_dma_buf_hint: Option<String>,
    pub osr_cef_accelerated_stub: bool,
    pub osr_accelerated_fd: Option<i32>,
    pub zoom_factor: f32,
}

impl Default for TabRenderMeta {
    fn default() -> Self {
        Self {
            document_title: String::new(),
            paint_backend: String::new(),
            cef_api_hash: None,
            renderer_id: 0,
            frame_width: 0,
            frame_height: 0,
            osr_pixel_format: String::new(),
            osr_byte_len: 0,
            osr_checksum_hex: String::new(),
            osr_preview_width: 0,
            osr_preview_height: 0,
            osr_preview_bgra_base64: String::new(),
            osr_full_shm_path: None,
            osr_dma_buf_hint: None,
            osr_cef_accelerated_stub: false,
            osr_accelerated_fd: None,
            zoom_factor: 1.0,
        }
    }
}

impl TabRenderMeta {
    pub fn from_navigation(n: &NavigationResult) -> Self {
        let (frame_width, frame_height, osr_byte_len) = Self::frame_dims_aligned_with_lvos(n);
        Self {
            document_title: n.title.clone(),
            paint_backend: n.paint_backend.clone(),
            cef_api_hash: n.cef_api_hash,
            renderer_id: n.renderer_id,
            frame_width,
            frame_height,
            osr_pixel_format: n.osr_pixel_format.clone(),
            osr_byte_len,
            osr_checksum_hex: n.osr_checksum_hex.clone(),
            osr_preview_width: n.osr_preview_width,
            osr_preview_height: n.osr_preview_height,
            osr_preview_bgra_base64: n.osr_preview_bgra_base64.clone(),
            osr_full_shm_path: n.osr_full_shm_path.clone(),
            osr_dma_buf_hint: n.osr_dma_buf_hint.clone(),
            osr_cef_accelerated_stub: n.osr_cef_accelerated_stub,
            osr_accelerated_fd: n.osr_accelerated_fd,
            zoom_factor: n.zoom_factor,
        }
    }

    /// LVOS dosya başlığı, IPC'deki frame_* için tek kaynak (resize / paint_tick uyumu).
    fn frame_dims_aligned_with_lvos(n: &NavigationResult) -> (u32, u32, u64) {
        let mut fw = n.frame_width;
        let mut fh = n.frame_height;
        let mut blen = n.osr_byte_len;
        if let Some(ref path) = n.osr_full_shm_path {
            if let Ok((w, h, _)) = lertiva_core::osr_shm::read_bgra(path) {
                if w > 0 && h > 0 {
                    fw = w;
                    fh = h;
                    blen = u64::from(w).saturating_mul(u64::from(h)).saturating_mul(4);
                }
            }
        }
        (fw, fh, blen)
    }
}

/// C2 — Chrome-like per-tab back/forward stack (S2 persist v2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TabNavHistory {
    pub entries: Vec<Url>,
    pub index: usize,
}

impl TabNavHistory {
    fn reset_with(url: Url) -> Self {
        Self {
            entries: vec![url],
            index: 0,
        }
    }

    fn commit(&mut self, url: Url) {
        if self.entries.is_empty() {
            self.entries.push(url);
            self.index = 0;
            return;
        }
        self.entries.truncate(self.index.saturating_add(1));
        self.entries.push(url);
        self.index = self.entries.len().saturating_sub(1);
    }

    fn can_go_back(&self) -> bool {
        self.index > 0
    }

    fn can_go_forward(&self) -> bool {
        self.index + 1 < self.entries.len()
    }

    fn persist_urls(&self) -> Vec<String> {
        self.entries.iter().map(|u| u.to_string()).collect()
    }

    fn restore_from_persist(urls: &[String], index: usize, fallback: &Url) -> Self {
        let mut entries = Vec::new();
        for s in urls {
            if let Ok(u) = parse_url(s) {
                entries.push(u);
            }
        }
        if entries.is_empty() {
            return Self::reset_with(fallback.clone());
        }
        let index = index.min(entries.len().saturating_sub(1));
        Self { entries, index }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tab {
    pub id: u32,
    pub kind: TabKind,
    pub title: String,
    pub render_meta: Option<TabRenderMeta>,
    pub(crate) nav_history: TabNavHistory,
    pub zoom_factor: f32,
    pub find_in_page: TabFindInPage,
    pub group_id: Option<u32>,
    pub pinned: bool,
    pub audio_muted: bool,
}

impl Tab {
    pub fn display_location(&self) -> String {
        match &self.kind {
            TabKind::Web(u) => u.to_string(),
            TabKind::Lertiva { link, .. } => link.to_string(),
        }
    }
}

/// S2 — oturum özet (startup / IPC).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct SessionRestoreSnapshot {
    pub active_tab_id: u32,
    pub tab_count: usize,
    pub locations: Vec<String>,
    pub persist_version: u32,
    pub nav_history_entries: usize,
    pub tab_group_count: usize,
    pub download_count: usize,
    pub omnibox_history_count: usize,
    pub pinned_tab_count: usize,
    pub closed_tab_count: usize,
    pub profile_id: String,
}

#[derive(Debug)]
pub struct ShellState {
    pub tabs: Vec<Tab>,
    pub active_tab_id: u32,
    pub integrations: IntegrationHub,
    bookmarks: bookmarks::BookmarkStore,
    pub tab_groups: Vec<TabGroup>,
    pub downloads: Vec<DownloadItem>,
    omnibox_history: Vec<OmniboxHistoryEntry>,
    closed_tabs: Vec<ClosedTabEntry>,
    site_permissions: SitePermissionsStore,
    site_zoom: site_zoom::SiteZoomStore,
    settings: ShellSettings,
    pub profile_id: String,
    /// CPF-4R-3 — önceki oturum kirli kapandı (restore banner).
    pub session_unclean_shutdown: bool,
    next_id: u32,
    next_group_id: u32,
    next_download_id: u32,
}

impl Default for ShellState {
    fn default() -> Self {
        let settings = ShellSettings::default();
        let default_zoom = settings.clamped_default_zoom();
        let url = parse_url(shell_settings::PRODUCT_NEWTAB_HOME).expect("static url");
        let nav_history = TabNavHistory::reset_with(url.clone());
        let tab = Tab {
            id: 1,
            kind: TabKind::Web(url),
            title: "New Tab".into(),
            render_meta: None,
            nav_history,
            zoom_factor: default_zoom,
            find_in_page: TabFindInPage::default(),
            group_id: None,
            pinned: false,
            audio_muted: false,
        };
        Self {
            tabs: vec![tab],
            active_tab_id: 1,
            integrations: IntegrationHub::new(),
            bookmarks: bookmarks::BookmarkStore::default(),
            tab_groups: Vec::new(),
            downloads: Vec::new(),
            omnibox_history: Vec::new(),
            closed_tabs: Vec::new(),
            site_permissions: SitePermissionsStore::default(),
            site_zoom: site_zoom::SiteZoomStore::default(),
            settings,
            profile_id: DEFAULT_PROFILE_ID.into(),
            session_unclean_shutdown: false,
            next_id: 2,
            next_group_id: 1,
            next_download_id: 1,
        }
    }
}

impl ShellState {
    pub fn new() -> Self {
        let s = Self::default();
        lertiva_core::sandbox::sync_production_sandbox_process_env(
            s.settings.production_sandbox_enabled,
        );
        lertiva_core::web_compat::sync_production_web_compat_process_env(
            s.settings.production_web_compat_enabled,
        );
        lertiva_extensions::sync_production_extensions_process_env(
            s.settings.production_extensions_enabled,
        );
        shell_settings::sync_privacy_prefs_process_env(&s.settings);
        shell_settings::sync_autofill_prefs_process_env(&s.settings);
        shell_settings::sync_performance_prefs_process_env(&s.settings);
        shell_settings::sync_accessibility_prefs_process_env(&s.settings);
        shell_settings::sync_language_prefs_process_env(&s.settings);
        s
    }

    pub fn with_integrations(hub: IntegrationHub) -> Self {
        let mut s = Self::new();
        s.integrations = hub;
        lertiva_core::sandbox::sync_production_sandbox_process_env(
            s.settings.production_sandbox_enabled,
        );
        lertiva_core::web_compat::sync_production_web_compat_process_env(
            s.settings.production_web_compat_enabled,
        );
        lertiva_extensions::sync_production_extensions_process_env(
            s.settings.production_extensions_enabled,
        );
        shell_settings::sync_privacy_prefs_process_env(&s.settings);
        shell_settings::sync_autofill_prefs_process_env(&s.settings);
        shell_settings::sync_performance_prefs_process_env(&s.settings);
        shell_settings::sync_accessibility_prefs_process_env(&s.settings);
        shell_settings::sync_language_prefs_process_env(&s.settings);
        s
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == self.active_tab_id)
    }

    pub fn bookmark_entries(&self) -> Vec<BookmarkEntry> {
        self.bookmarks.all_url_entries()
    }

    /// Chrome-like: bookmark active tab URL + title (dedupe by URL).
    pub fn add_bookmark_active_tab(&mut self) -> Result<BookmarkEntry, ShellError> {
        self.add_bookmark_active_tab_in_folder(None)
    }

    pub fn add_bookmark_active_tab_in_folder(
        &mut self,
        parent_id: Option<u32>,
    ) -> Result<BookmarkEntry, ShellError> {
        let tab = self.active_tab().ok_or(ShellError::NoActiveTab)?.clone();
        let url = match &tab.kind {
            TabKind::Web(u) => u.to_string(),
            TabKind::Lertiva { link, .. } => link.to_string(),
        };
        let title = if tab.title.trim().is_empty() {
            url.clone()
        } else {
            tab.title.clone()
        };
        self.bookmarks.add_url_active(parent_id, url, title)
    }

    pub fn create_bookmark_folder(
        &mut self,
        parent_id: Option<u32>,
        title: &str,
    ) -> Result<u32, ShellError> {
        self.bookmarks.create_folder(parent_id, title)
    }

    pub fn bookmark_folder_children(
        &self,
        folder_id: u32,
    ) -> Result<Vec<BookmarkFolderChild>, ShellError> {
        self.bookmarks.folder_children(folder_id)
    }

    pub fn reorder_bookmark_bar(
        &mut self,
        from_index: usize,
        to_index: usize,
    ) -> Result<(), ShellError> {
        self.bookmarks.reorder_bar_root(from_index, to_index)
    }

    pub fn move_bookmark_bar_into_folder(
        &mut self,
        bar_index: usize,
        folder_id: u32,
    ) -> Result<(), ShellError> {
        self.bookmarks
            .move_bar_index_into_folder(bar_index, folder_id)
    }

    pub fn navigate_bookmark(&mut self, index: usize) -> Result<u32, ShellError> {
        let url = self.bookmarks.navigate_bar_index(index)?;
        self.navigate_active(&url)?;
        Ok(self.active_tab_id)
    }

    pub fn navigate_bookmark_by_id(&mut self, id: u32) -> Result<u32, ShellError> {
        let url = self.bookmarks.navigate_node_id(id)?;
        self.navigate_active(&url)?;
        Ok(self.active_tab_id)
    }

    pub fn bookmark_bar_status(&self) -> BookmarkBarStatus {
        let mut bar = self.bookmarks.bar_status();
        bar.bar_visible = self.settings.bookmark_bar_visible;
        bar
    }

    pub fn shell_settings(&self) -> ShellSettings {
        self.settings.clone()
    }

    /// ADR-471 F6.2 — AB arama motoru seçim ekranı.
    pub fn complete_eu_search_choice(&mut self, engine: SearchEngine) -> Result<(), ShellError> {
        search_eu_choice::apply_eu_search_choice(&mut self.settings, engine)
    }

    /// ADR-470 F2 — omnibox / NTP / öneri URL çözümü (sayaç + yüzey).
    pub fn resolve_omnibox_input_surface(
        &mut self,
        raw: &str,
        surface: SearchDispatchSurface,
    ) -> Result<Url, ShellError> {
        resolve_omnibox_input_surface(&self.settings, raw, surface)
    }

    pub fn search_provider_status(&self) -> SearchProviderStatus {
        evaluate_search_provider_status(&self.settings)
    }

    pub fn eu_search_choice_status(&self) -> EuSearchChoiceStatus {
        search_eu_choice::eu_search_choice_status(&self.settings)
    }

    pub fn update_shell_settings(&mut self, settings: ShellSettings) -> Result<(), ShellError> {
        settings.validate()?;
        let clear_site_zoom = self.settings.remember_site_zoom && !settings.remember_site_zoom;
        self.settings = settings;
        lertiva_core::sandbox::sync_production_sandbox_process_env(
            self.settings.production_sandbox_enabled,
        );
        lertiva_core::web_compat::sync_production_web_compat_process_env(
            self.settings.production_web_compat_enabled,
        );
        lertiva_extensions::sync_production_extensions_process_env(
            self.settings.production_extensions_enabled,
        );
        shell_settings::sync_privacy_prefs_process_env(&self.settings);
        shell_settings::sync_autofill_prefs_process_env(&self.settings);
        shell_settings::sync_performance_prefs_process_env(&self.settings);
        shell_settings::sync_accessibility_prefs_process_env(&self.settings);
        shell_settings::sync_language_prefs_process_env(&self.settings);
        if clear_site_zoom {
            self.site_zoom.clear();
        }
        Ok(())
    }

    pub fn resolve_download_directory(&self) -> Result<std::path::PathBuf, ShellError> {
        self.settings.resolve_download_directory()
    }

    /// S25 — indirme hedef yolu (ayar açıksa `explicit_destination` zorunlu).
    pub fn plan_download_path(
        &self,
        filename: &str,
        url: &str,
        explicit_destination: Option<&str>,
    ) -> Result<std::path::PathBuf, ShellError> {
        let name = sanitize_download_filename(filename, url);
        if self.settings.ask_where_to_save_each_time {
            let raw = explicit_destination
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or(ShellError::DownloadDestinationRequired)?;
            let path = std::path::PathBuf::from(raw);
            if path.is_dir() {
                return Ok(downloads::unique_path_in_directory(&path, &name));
            }
            if raw.contains('\0') {
                return Err(ShellError::InvalidDownloadDirectory);
            }
            if let Some(parent) = path.parent() {
                if parent.as_os_str().is_empty() {
                    return Err(ShellError::InvalidDownloadDirectory);
                }
            } else {
                return Err(ShellError::InvalidDownloadDirectory);
            }
            return Ok(path);
        }
        let dir = self.resolve_download_directory()?;
        Ok(downloads::unique_path_in_directory(&dir, &name))
    }

    /// S18 — açılışta sekme şeridini ayara göre daralt (yer imleri/ayarlar korunur).
    pub fn apply_startup_policy(&mut self) {
        if matches!(
            self.settings.startup_mode,
            ShellStartupMode::RestoreLastSession
        ) {
            return;
        }
        let urls = match self.settings.startup_mode {
            ShellStartupMode::OpenStartupPages => {
                let mut out = Vec::new();
                for raw in &self.settings.startup_pages {
                    let t = raw.trim();
                    if t.is_empty() {
                        continue;
                    }
                    if let Ok(url) = shell_settings::resolve_omnibox_input(&self.settings, t) {
                        out.push(url);
                    }
                }
                if out.is_empty() {
                    shell_settings::resolve_omnibox_input(&self.settings, "")
                        .ok()
                        .into_iter()
                        .collect()
                } else {
                    out
                }
            }
            ShellStartupMode::OpenHomepage | ShellStartupMode::RestoreLastSession => {
                shell_settings::resolve_omnibox_input(&self.settings, "")
                    .ok()
                    .into_iter()
                    .collect()
            }
        };
        if urls.is_empty() {
            return;
        }
        let mut tabs = Vec::with_capacity(urls.len());
        let mut next_id = 1u32;
        for url in urls {
            let title = url.host.clone();
            let nav_history = TabNavHistory::reset_with(url.clone());
            tabs.push(Tab {
                id: next_id,
                kind: TabKind::Web(url),
                title,
                render_meta: None,
                nav_history,
                zoom_factor: self.settings.clamped_default_zoom(),
                find_in_page: TabFindInPage::default(),
                group_id: None,
                pinned: false,
                audio_muted: false,
            });
            next_id += 1;
        }
        self.tabs = tabs;
        self.active_tab_id = 1;
        self.next_id = self.next_id.max(next_id);
        self.closed_tabs.clear();
        self.tab_groups.clear();
    }

    pub fn bookmark_count_for_insight(&self) -> usize {
        self.bookmarks.node_count()
    }

    pub fn closed_tab_count_for_insight(&self) -> usize {
        self.closed_tabs.len()
    }

    pub fn remove_bookmark(&mut self, index: usize) -> Result<(), ShellError> {
        self.bookmarks.remove_bar_index(index)
    }

    pub fn rename_bookmark(
        &mut self,
        index: usize,
        title: &str,
    ) -> Result<BookmarkEntry, ShellError> {
        self.bookmarks.rename_bar_index(index, title)
    }

    pub fn new_tab(&mut self, raw_url: &str) -> Result<u32, ShellError> {
        if self.tabs.len() >= MAX_TABS_DEFAULT {
            return Err(ShellError::TabLimitReached);
        }
        let url = shell_settings::resolve_omnibox_input(&self.settings, raw_url)?;
        let group_id = self.active_tab().and_then(|t| t.group_id);
        let id = self.next_id;
        self.next_id += 1;
        let title = url.host.clone();
        let zoom_factor = self.zoom_for_web_url(&url);
        let nav_history = TabNavHistory::reset_with(url.clone());
        self.tabs.push(Tab {
            id,
            kind: TabKind::Web(url),
            title,
            render_meta: None,
            nav_history,
            zoom_factor,
            find_in_page: TabFindInPage::default(),
            group_id,
            pinned: false,
            audio_muted: false,
        });
        self.active_tab_id = id;
        Ok(id)
    }

    fn zoom_for_web_url(&self, url: &lertiva_net::Url) -> f32 {
        if self.settings.remember_site_zoom {
            if let Some(origin) = site_permissions::origin_from_url(&url.to_string()) {
                if let Some(z) = self.site_zoom.get(&origin) {
                    return z;
                }
            }
        }
        self.settings.clamped_default_zoom()
    }

    fn sync_site_zoom_from_active_tab(&mut self) {
        if !self.settings.remember_site_zoom {
            return;
        }
        if let Some(origin) = self.active_site_origin() {
            let factor = self.active_zoom_factor();
            self.site_zoom.set(origin, factor);
        }
    }

    fn apply_remembered_zoom(
        tab: &mut Tab,
        settings: &ShellSettings,
        store: &site_zoom::SiteZoomStore,
    ) {
        if !settings.remember_site_zoom {
            tab.zoom_factor = settings.clamped_default_zoom();
            return;
        }
        let TabKind::Web(url) = &tab.kind else {
            return;
        };
        let Some(origin) = site_permissions::origin_from_url(&url.to_string()) else {
            return;
        };
        tab.zoom_factor = store
            .get(&origin)
            .unwrap_or_else(|| settings.clamped_default_zoom());
    }

    pub fn navigate_active(&mut self, raw_url: &str) -> Result<(), ShellError> {
        let trimmed = raw_url.trim();
        if trimmed.to_ascii_lowercase().starts_with("lertiva://") {
            return self.navigate_lertiva(trimmed);
        }
        let url = shell_settings::resolve_omnibox_input(&self.settings, trimmed)?;
        policy_check_top_level(&url)?;
        let active_id = self.active_tab_id;
        let (loc, title) = {
            let tab = self
                .tabs
                .iter_mut()
                .find(|t| t.id == active_id)
                .ok_or(ShellError::NoActiveTab)?;
            tab.title = url.host.clone();
            if !matches!(&tab.kind, TabKind::Web(_)) {
                tab.nav_history = TabNavHistory::reset_with(url.clone());
            }
            tab.nav_history.commit(url.clone());
            tab.kind = TabKind::Web(url);
            tab.render_meta = None;
            Self::apply_remembered_zoom(tab, &self.settings, &self.site_zoom);
            (tab.display_location(), tab.title.clone())
        };
        self.record_omnibox_visit(&loc, &title);
        Ok(())
    }

    /// C2 — navigate back on the active web tab.
    pub fn go_back_active(&mut self) -> Result<(), ShellError> {
        let active_id = self.active_tab_id;
        let embedded_exit = {
            let tab = self
                .tabs
                .iter()
                .find(|t| t.id == active_id)
                .ok_or(ShellError::NoActiveTab)?;
            if tab.nav_history.can_go_back() {
                false
            } else {
                let loc = tab.display_location();
                is_shell_embedded_page_url(&loc) && !is_product_newtab_url(&loc)
            }
        };
        if embedded_exit {
            return self.navigate_home_active();
        }
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == active_id)
            .ok_or(ShellError::NoActiveTab)?;
        if !tab.nav_history.can_go_back() {
            return Err(ShellError::HistoryBoundary);
        }
        tab.nav_history.index -= 1;
        let url = tab.nav_history.entries[tab.nav_history.index].clone();
        tab.title = url.host.clone();
        tab.kind = TabKind::Web(url);
        tab.render_meta = None;
        Self::apply_remembered_zoom(tab, &self.settings, &self.site_zoom);
        Ok(())
    }

    /// C2 — navigate forward on the active web tab.
    pub fn go_forward_active(&mut self) -> Result<(), ShellError> {
        let active_id = self.active_tab_id;
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == active_id)
            .ok_or(ShellError::NoActiveTab)?;
        if !tab.nav_history.can_go_forward() {
            return Err(ShellError::HistoryBoundary);
        }
        tab.nav_history.index += 1;
        let url = tab.nav_history.entries[tab.nav_history.index].clone();
        tab.title = url.host.clone();
        tab.kind = TabKind::Web(url);
        tab.render_meta = None;
        Self::apply_remembered_zoom(tab, &self.settings, &self.site_zoom);
        Ok(())
    }

    /// S23 — ayarlı ana sayfaya git (boş omnibox çözümü).
    pub fn navigate_home_active(&mut self) -> Result<(), ShellError> {
        self.navigate_active("")
    }

    pub fn set_active_zoom(&mut self, factor: f32) -> Result<f32, ShellError> {
        let clamped = factor.clamp(0.5, 3.0);
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == self.active_tab_id)
            .ok_or(ShellError::NoActiveTab)?;
        tab.zoom_factor = clamped;
        self.sync_site_zoom_from_active_tab();
        Ok(clamped)
    }

    pub fn adjust_active_zoom(&mut self, delta: f32) -> Result<f32, ShellError> {
        let next = self.active_zoom_factor() + delta;
        self.set_active_zoom(next)
    }

    pub fn reset_active_zoom(&mut self) -> Result<f32, ShellError> {
        self.set_active_zoom(self.settings.clamped_default_zoom())
    }

    pub fn active_zoom_factor(&self) -> f32 {
        self.active_tab().map(|t| t.zoom_factor).unwrap_or(1.0)
    }

    pub fn find_in_page_status(&self) -> FindInPageStatus {
        self.active_tab()
            .map(|t| (&t.find_in_page).into())
            .unwrap_or_default()
    }

    pub fn close_find_in_page(&mut self) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == self.active_tab_id) {
            tab.find_in_page.bar_open = false;
        }
    }

    pub fn apply_active_find_from_renderer(
        &mut self,
        result: &FindInPageResult,
    ) -> Result<(), ShellError> {
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == self.active_tab_id)
            .ok_or(ShellError::NoActiveTab)?;
        apply_renderer_result(
            &mut tab.find_in_page,
            result.query.clone(),
            result.match_count,
            result.active_match,
        );
        Ok(())
    }

    /// S3 — fallback when renderer IPC yok (ör. `lertiva://` sekmeleri).
    pub fn find_in_page_active_local(
        &mut self,
        query: &str,
        forward: bool,
        match_case: bool,
    ) -> Result<FindInPageStatus, ShellError> {
        let active_id = self.active_tab_id;
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == active_id)
            .ok_or(ShellError::NoActiveTab)?;
        let haystack = match &tab.kind {
            TabKind::Lertiva { preview_json, .. } => {
                format!("{} {}\n{}", tab.title, tab.display_location(), preview_json)
            }
            TabKind::Web(url) => format!("{} {}", tab.title, url),
        };
        Ok(advance_find(
            &mut tab.find_in_page,
            &haystack,
            query,
            forward,
            match_case,
            false,
        ))
    }

    pub fn session_restore_snapshot(&self) -> SessionRestoreSnapshot {
        let nav_history_entries = self.tabs.iter().map(|t| t.nav_history.entries.len()).sum();
        SessionRestoreSnapshot {
            active_tab_id: self.active_tab_id,
            tab_count: self.tabs.len(),
            locations: self.tabs.iter().map(|t| t.display_location()).collect(),
            persist_version: PERSIST_VERSION,
            nav_history_entries,
            tab_group_count: self.tab_groups.len(),
            download_count: self.downloads.len(),
            omnibox_history_count: self.omnibox_history.len(),
            pinned_tab_count: self.tabs.iter().filter(|t| t.pinned).count(),
            closed_tab_count: self.closed_tabs.len(),
            profile_id: self.profile_id.clone(),
        }
    }

    pub fn omnibox_suggestions(&self, query: &str, limit: usize) -> OmniboxSuggestions {
        let bookmarks: Vec<(String, String)> = self
            .bookmark_entries()
            .into_iter()
            .map(|b| (b.url, b.title))
            .collect();
        cpf4_omnibox_advanced::build_suggestions_cpf4_omnibox_advanced(
            &self.omnibox_history,
            &bookmarks,
            query,
            limit,
            &self.settings,
        )
    }

    fn record_omnibox_visit(&mut self, url: &str, title: &str) {
        omnibox_history::record_visit(&mut self.omnibox_history, url, title);
    }

    fn touch_omnibox_title(&mut self, url: &str, title: &str) {
        omnibox_history::update_title_for_url(&mut self.omnibox_history, url, title);
    }

    /// OSR commit'i belirli bir sekmeye yazar (arka plan navigate için zorunlu).
    pub fn set_tab_render_meta(
        &mut self,
        tab_id: u32,
        meta: TabRenderMeta,
    ) -> Result<(), ShellError> {
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == tab_id)
            .ok_or(ShellError::TabNotFound)?;
        if !meta.document_title.is_empty() {
            tab.title = meta.document_title.clone();
        }
        tab.render_meta = Some(meta);
        Ok(())
    }

    pub fn set_active_render_meta(&mut self, meta: TabRenderMeta) -> Result<(), ShellError> {
        self.set_tab_render_meta(self.active_tab_id, meta)
    }

    /// UD2.5 — navigation commit sonrası sekme başlığını renderer ile hizala.
    pub fn set_document_title_from_renderer(
        &mut self,
        tab_id: u32,
        title: &str,
    ) -> Result<(), ShellError> {
        let loc = {
            let tab = self
                .tabs
                .iter_mut()
                .find(|t| t.id == tab_id)
                .ok_or(ShellError::TabNotFound)?;
            tab.title = title.to_string();
            if let Some(meta) = &mut tab.render_meta {
                meta.document_title = title.to_string();
            }
            tab.display_location()
        };
        self.touch_omnibox_title(&loc, title);
        Ok(())
    }

    pub fn active_document_title(&self) -> Option<String> {
        self.active_tab().and_then(|t| {
            t.render_meta
                .as_ref()
                .filter(|m| !m.document_title.is_empty())
                .map(|m| m.document_title.clone())
                .or_else(|| Some(t.title.clone()))
        })
    }

    /// B10 — `chrome.tabs.query({ active: true })` için aktif sekme özeti.
    pub fn active_tabs_query_snapshot(&self) -> Result<(u32, String), ShellError> {
        let tab = self.active_tab().ok_or(ShellError::NoActiveTab)?;
        Ok((tab.id, tab.display_location()))
    }

    pub fn tab_summaries(&self) -> Vec<TabSummary> {
        self.tabs
            .iter()
            .filter(|t| self.tab_visible_in_strip(t))
            .map(|t| self.tab_summary(t))
            .collect()
    }

    pub fn tab_groups_status(&self) -> TabGroupsStatus {
        let groups = self
            .tab_groups
            .iter()
            .map(|g| TabGroupView {
                id: g.id,
                label: g.label.clone(),
                color: g.color.clone(),
                collapsed: g.collapsed,
                tab_ids: self
                    .tabs
                    .iter()
                    .filter(|t| t.group_id == Some(g.id))
                    .map(|t| t.id)
                    .collect(),
            })
            .collect();
        TabGroupsStatus { groups }
    }

    /// S5 — aktif sekmeyi yeni gruba ata (yoksa oluştur).
    pub fn create_tab_group(&mut self, label: &str) -> Result<TabGroup, ShellError> {
        let label = sanitize_group_label(label).ok_or(ShellError::InvalidTabGroupLabel)?;
        let id = self.next_group_id;
        self.next_group_id += 1;
        let group = TabGroup {
            id,
            label,
            color: color_for_group_id(id),
            collapsed: false,
        };
        self.tab_groups.push(group.clone());
        let active = self.active_tab_id;
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == active) {
            tab.group_id = Some(id);
        }
        Ok(group)
    }

    pub fn assign_tab_to_group(&mut self, tab_id: u32, group_id: u32) -> Result<(), ShellError> {
        if !self.tab_groups.iter().any(|g| g.id == group_id) {
            return Err(ShellError::TabGroupNotFound);
        }
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == tab_id)
            .ok_or(ShellError::TabNotFound)?;
        tab.group_id = Some(group_id);
        Ok(())
    }

    pub fn ungroup_tab(&mut self, tab_id: u32) -> Result<(), ShellError> {
        let tab = self
            .tabs
            .iter_mut()
            .find(|t| t.id == tab_id)
            .ok_or(ShellError::TabNotFound)?;
        tab.group_id = None;
        self.prune_empty_tab_groups();
        Ok(())
    }

    pub fn ungroup_active_tab(&mut self) -> Result<(), ShellError> {
        let id = self.active_tab_id;
        self.ungroup_tab(id)
    }

    pub fn rename_tab_group(&mut self, group_id: u32, label: &str) -> Result<TabGroup, ShellError> {
        let label = sanitize_group_label(label).ok_or(ShellError::InvalidTabGroupLabel)?;
        let group = self
            .tab_groups
            .iter_mut()
            .find(|g| g.id == group_id)
            .ok_or(ShellError::TabGroupNotFound)?;
        group.label = label;
        Ok(group.clone())
    }

    pub fn toggle_pin_tab(&mut self, tab_id: u32) -> Result<bool, ShellError> {
        let pinned = {
            let tab = self
                .tabs
                .iter_mut()
                .find(|t| t.id == tab_id)
                .ok_or(ShellError::TabNotFound)?;
            tab.pinned = !tab.pinned;
            tab.pinned
        };
        tab_strip::partition_pinned_first(&mut self.tabs);
        Ok(pinned)
    }

    pub fn reorder_tab(
        &mut self,
        tab_id: u32,
        before_tab_id: Option<u32>,
    ) -> Result<(), ShellError> {
        tab_strip::reorder_tab(&mut self.tabs, tab_id, before_tab_id).map_err(Into::into)
    }

    pub fn toggle_tab_group_collapsed(&mut self, group_id: u32) -> Result<bool, ShellError> {
        let group = self
            .tab_groups
            .iter_mut()
            .find(|g| g.id == group_id)
            .ok_or(ShellError::TabGroupNotFound)?;
        group.collapsed = !group.collapsed;
        Ok(group.collapsed)
    }

    fn tab_summary(&self, tab: &Tab) -> TabSummary {
        let (group_id, group_label, group_color, group_collapsed) = if let Some(gid) = tab.group_id
        {
            if let Some(g) = self.tab_groups.iter().find(|g| g.id == gid) {
                (
                    Some(gid),
                    Some(g.label.clone()),
                    Some(g.color.clone()),
                    Some(g.collapsed),
                )
            } else {
                (None, None, None, None)
            }
        } else {
            (None, None, None, None)
        };
        TabSummary {
            id: tab.id,
            title: tab.title.clone(),
            location: tab.display_location(),
            is_active: tab.id == self.active_tab_id,
            group_id,
            group_label,
            group_color,
            group_collapsed,
            pinned: tab.pinned,
            audible: cpf4_tab_advanced::tab_audible(tab),
            audio_muted: tab.audio_muted,
        }
    }

    fn tab_visible_in_strip(&self, tab: &Tab) -> bool {
        let Some(gid) = tab.group_id else {
            return true;
        };
        let Some(group) = self.tab_groups.iter().find(|g| g.id == gid) else {
            return true;
        };
        if !group.collapsed {
            return true;
        }
        self.collapsed_group_representative(gid) == Some(tab.id)
    }

    fn collapsed_group_representative(&self, group_id: u32) -> Option<u32> {
        if self
            .tabs
            .iter()
            .any(|t| t.id == self.active_tab_id && t.group_id == Some(group_id))
        {
            return Some(self.active_tab_id);
        }
        self.first_tab_id_in_group(group_id)
    }

    fn first_tab_id_in_group(&self, group_id: u32) -> Option<u32> {
        self.tabs
            .iter()
            .find(|t| t.group_id == Some(group_id))
            .map(|t| t.id)
    }

    fn prune_empty_tab_groups(&mut self) {
        self.tab_groups
            .retain(|g| self.tabs.iter().any(|t| t.group_id == Some(g.id)));
    }

    pub fn download_shelf_status(&self) -> DownloadShelfStatus {
        DownloadShelfStatus {
            item_count: self.downloads.len(),
            items: self.downloads.clone(),
        }
    }

    /// S6 — aktif sekmeden kuyruğa ekle (CEF `OnBeforeDownload` sonraki).
    pub fn queue_download_active_tab(
        &mut self,
        filename: Option<&str>,
    ) -> Result<DownloadItem, ShellError> {
        let tab = self.active_tab().ok_or(ShellError::NoActiveTab)?.clone();
        let url = tab.display_location();
        let name = sanitize_download_filename(filename.unwrap_or(""), &url);
        Ok(self.queue_download(&url, &name, tab.id))
    }

    pub fn queue_download(&mut self, url: &str, filename: &str, tab_id: u32) -> DownloadItem {
        let id = self.next_download_id;
        self.next_download_id += 1;
        let item = DownloadItem {
            id,
            url: url.to_string(),
            filename: sanitize_download_filename(filename, url),
            state: DownloadState::Queued,
            path: None,
            bytes_written: 0,
            total_bytes: None,
            error: None,
            tab_id,
        };
        self.downloads.push(item.clone());
        item
    }

    pub fn mark_download_in_progress(&mut self, id: u32) -> Result<(), ShellError> {
        let item = self
            .downloads
            .iter_mut()
            .find(|d| d.id == id)
            .ok_or(ShellError::DownloadNotFound)?;
        item.state = DownloadState::InProgress;
        item.error = None;
        Ok(())
    }

    pub fn update_download_progress(
        &mut self,
        id: u32,
        bytes_written: u64,
        total_bytes: Option<u64>,
    ) -> Result<(), ShellError> {
        let item = self
            .downloads
            .iter_mut()
            .find(|d| d.id == id)
            .ok_or(ShellError::DownloadNotFound)?;
        if item.state == DownloadState::Cancelled {
            return Ok(());
        }
        item.bytes_written = bytes_written;
        if let Some(total) = total_bytes.filter(|t| *t > 0) {
            item.total_bytes = Some(total);
        }
        Ok(())
    }

    /// CPF-4.4 — kuyruk veya devam eden indirmeyi iptal et.
    pub fn cancel_download(&mut self, id: u32) -> Result<(), ShellError> {
        let item = self
            .downloads
            .iter_mut()
            .find(|d| d.id == id)
            .ok_or(ShellError::DownloadNotFound)?;
        if !matches!(
            item.state,
            DownloadState::Queued | DownloadState::InProgress
        ) {
            return Err(ShellError::DownloadNotCancellable);
        }
        item.state = DownloadState::Cancelled;
        item.error = Some("cancelled".into());
        Ok(())
    }

    pub fn mark_download_complete(
        &mut self,
        id: u32,
        path: String,
        bytes_written: u64,
    ) -> Result<DownloadItem, ShellError> {
        let item = self
            .downloads
            .iter_mut()
            .find(|d| d.id == id)
            .ok_or(ShellError::DownloadNotFound)?;
        if item.state == DownloadState::Cancelled {
            let _ = std::fs::remove_file(&path);
            return Ok(item.clone());
        }
        item.state = DownloadState::Complete;
        item.path = Some(path);
        item.bytes_written = bytes_written;
        item.error = None;
        Ok(item.clone())
    }

    pub fn mark_download_failed(&mut self, id: u32, message: &str) -> Result<(), ShellError> {
        let item = self
            .downloads
            .iter_mut()
            .find(|d| d.id == id)
            .ok_or(ShellError::DownloadNotFound)?;
        if item.state == DownloadState::Cancelled {
            return Ok(());
        }
        item.state = DownloadState::Failed;
        item.error = Some(message.to_string());
        Ok(())
    }

    /// S29 — tamamlanmış indirmenin dosya yolu (harici açıcı için).
    pub fn openable_download_path(&self, id: u32) -> Result<std::path::PathBuf, ShellError> {
        let item = self
            .downloads
            .iter()
            .find(|d| d.id == id)
            .ok_or(ShellError::DownloadNotFound)?;
        if item.state != DownloadState::Complete {
            return Err(ShellError::DownloadNotOpenable);
        }
        let path = item.path.as_ref().ok_or(ShellError::DownloadNotOpenable)?;
        if path.contains('\0') {
            return Err(ShellError::DownloadNotOpenable);
        }
        Ok(std::path::PathBuf::from(path))
    }

    /// S30 — tamamlanmış indirmeyi dosya yöneticisinde göster (S29 ile aynı doğrulama).
    pub fn show_in_folder_download_path(&self, id: u32) -> Result<std::path::PathBuf, ShellError> {
        self.openable_download_path(id)
    }

    /// S31 — tamamlanmış indirmenin dosya yolu (panoya kopyalama).
    pub fn copyable_download_path(&self, id: u32) -> Result<std::path::PathBuf, ShellError> {
        self.openable_download_path(id)
    }

    pub fn remove_download(&mut self, id: u32) -> Result<(), ShellError> {
        let pos = self
            .downloads
            .iter()
            .position(|d| d.id == id)
            .ok_or(ShellError::DownloadNotFound)?;
        self.downloads.remove(pos);
        Ok(())
    }

    /// S33 — tamamlanmış indirmeleri raftan kaldır (dosyayı silmez).
    pub fn clear_completed_downloads(&mut self) -> usize {
        let before = self.downloads.len();
        self.downloads
            .retain(|d| d.state != DownloadState::Complete);
        before - self.downloads.len()
    }

    /// S34 — başarısız indirmeleri raftan kaldır.
    pub fn clear_failed_downloads(&mut self) -> usize {
        let before = self.downloads.len();
        self.downloads.retain(|d| d.state != DownloadState::Failed);
        before - self.downloads.len()
    }

    /// S37 — kuyruk ve devam eden indirmeleri raftan kaldır (aktif HTTP’yi iptal etmez).
    pub fn clear_pending_downloads(&mut self) -> usize {
        let before = self.downloads.len();
        self.downloads
            .retain(|d| d.state != DownloadState::Queued && d.state != DownloadState::InProgress);
        before - self.downloads.len()
    }

    /// S38 — başarısız indirmeyi yeniden kuyruğa al (URL + dosya adı korunur).
    pub fn retry_failed_download(&mut self, id: u32) -> Result<DownloadItem, ShellError> {
        let item = self
            .downloads
            .iter_mut()
            .find(|d| d.id == id)
            .ok_or(ShellError::DownloadNotFound)?;
        if item.state != DownloadState::Failed {
            return Err(ShellError::DownloadNotRetryable);
        }
        item.state = DownloadState::Queued;
        item.path = None;
        item.bytes_written = 0;
        item.error = None;
        Ok(item.clone())
    }

    /// S39 — tüm indirme satırlarını raftan kaldır.
    pub fn clear_all_downloads(&mut self) -> usize {
        let n = self.downloads.len();
        self.downloads.clear();
        n
    }

    pub fn activate_tab(&mut self, tab_id: u32) -> Result<(), ShellError> {
        if !self.tabs.iter().any(|t| t.id == tab_id) {
            return Err(ShellError::TabNotFound);
        }
        self.active_tab_id = tab_id;
        Ok(())
    }

    pub fn close_tab(&mut self, tab_id: u32) -> Result<(), ShellError> {
        if self.tabs.len() <= 1 {
            return Err(ShellError::LastTab);
        }
        let pos = self
            .tabs
            .iter()
            .position(|t| t.id == tab_id)
            .ok_or(ShellError::TabNotFound)?;
        let closed = self.tabs[pos].clone();
        closed_tabs::push_from_tab(&mut self.closed_tabs, &closed);
        self.tabs.remove(pos);
        if self.active_tab_id == tab_id {
            self.active_tab_id = self
                .tabs
                .last()
                .map(|t| t.id)
                .ok_or(ShellError::NoActiveTab)?;
        }
        Ok(())
    }

    /// S12 — Ctrl+Shift+T: reopen most recently closed tab.
    pub fn reopen_closed_tab(&mut self) -> Result<u32, ShellError> {
        if self.tabs.len() >= MAX_TABS_DEFAULT {
            return Err(ShellError::TabLimitReached);
        }
        let entry = self
            .closed_tabs
            .first()
            .cloned()
            .ok_or(ShellError::NoClosedTabs)?;
        self.closed_tabs.remove(0);
        let id = self.next_id;
        self.next_id += 1;
        let tab = closed_tabs::entry_to_tab(id, &entry).map_err(|_| ShellError::NoClosedTabs)?;
        self.tabs.push(tab);
        tab_strip::partition_pinned_first(&mut self.tabs);
        self.active_tab_id = id;
        Ok(id)
    }

    pub fn closed_tabs_status(&self) -> ClosedTabsStatus {
        closed_tabs::status(&self.closed_tabs)
    }

    pub fn browsing_history_status(&self, query: &str, limit: usize) -> BrowsingHistoryStatus {
        browsing_history::list(&self.omnibox_history, query, limit)
    }

    pub fn clear_browsing_history(&mut self) {
        browsing_history::clear(&mut self.omnibox_history);
    }

    pub fn remove_browsing_history_entry(&mut self, url: &str) -> Result<(), ShellError> {
        browsing_history::remove_url(&mut self.omnibox_history, url)
    }

    pub fn active_site_origin(&self) -> Option<String> {
        self.active_tab().and_then(|t| match &t.kind {
            TabKind::Web(u) => site_permissions::origin_from_url(&u.to_string()),
            TabKind::Lertiva { .. } => None,
        })
    }

    pub fn site_permissions_panel(&self) -> SitePermissionsPanelStatus {
        self.site_permissions_panel_for_origin(None)
    }

    pub fn site_permissions_panel_for_origin(
        &self,
        origin: Option<&str>,
    ) -> SitePermissionsPanelStatus {
        let resolved = origin
            .and_then(|o| site_permissions::normalize_origin(o).ok())
            .or_else(|| {
                self.active_site_origin()
                    .filter(|o| !o.to_ascii_lowercase().contains("permissions.lertivaint"))
            });
        self.site_permissions.panel_for_origin(resolved.as_deref())
    }

    pub fn set_site_permission(
        &mut self,
        origin: &str,
        kind: SitePermissionKind,
        decision: SitePermissionDecision,
    ) -> Result<(), ShellError> {
        self.site_permissions.set(origin, kind, decision)
    }

    /// Re-run navigation for the active tab (same URL / lertiva link).
    pub fn active_can_go_back(&self) -> bool {
        self.active_tab()
            .is_some_and(|t| t.nav_history.can_go_back())
    }

    pub fn active_can_go_forward(&self) -> bool {
        self.active_tab()
            .is_some_and(|t| t.nav_history.can_go_forward())
    }

    /// UD2.3 — aktif sekmede önbellekli OSR meta.
    pub fn active_render_meta_cached(&self) -> Option<TabRenderMeta> {
        self.active_tab().and_then(|t| t.render_meta.clone())
    }

    /// P3 — Bozuk persist: yinelenen id, sekme bütçesi aşımı, geçersiz active_tab_id.
    pub fn repair_tab_strip_after_load(&mut self) {
        if self.tabs.is_empty() {
            return;
        }
        let mut by_id: HashMap<u32, Tab> = HashMap::new();
        for tab in std::mem::take(&mut self.tabs) {
            by_id.insert(tab.id, tab);
        }
        let mut tabs: Vec<Tab> = by_id.into_values().collect();
        tabs.sort_by_key(|t| t.id);
        if tabs.len() > MAX_TABS_DEFAULT {
            let active = self.active_tab_id;
            let mut trimmed = Vec::with_capacity(MAX_TABS_DEFAULT);
            if let Some(pos) = tabs.iter().position(|t| t.id == active) {
                trimmed.push(tabs.remove(pos));
            }
            for tab in tabs {
                if trimmed.len() >= MAX_TABS_DEFAULT {
                    break;
                }
                trimmed.push(tab);
            }
            tabs = trimmed;
        }
        if tabs.is_empty() {
            return;
        }
        if !tabs.iter().any(|t| t.id == self.active_tab_id) {
            self.active_tab_id = tabs[0].id;
        }
        self.next_id = tabs
            .iter()
            .map(|t| t.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        self.tabs = tabs;
    }

    pub fn refresh_active(&mut self) -> Result<String, ShellError> {
        let active_id = self.active_tab_id;
        let tab = self
            .tabs
            .iter()
            .find(|t| t.id == active_id)
            .ok_or(ShellError::NoActiveTab)?;
        let location = tab.display_location();
        if matches!(&tab.kind, TabKind::Lertiva { .. }) {
            return self.navigate_lertiva(&location).map(|()| location);
        }
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == active_id) {
            tab.render_meta = None;
        }
        Ok(location)
    }

    pub fn persist_if_enabled(&self) {
        self.persist_if_enabled_for_window(cpf4r6_windows::PRIMARY_WINDOW_LABEL);
    }

    pub fn persist_if_enabled_for_window(&self, window_label: &str) {
        if !persist_enabled() {
            return;
        }
        let Ok(path) = persist_path_for_window(&self.profile_id, window_label) else {
            return;
        };
        let snapshot = ShellPersistFile::from_state(self);
        if let Ok(json) = serde_json::to_string_pretty(&snapshot) {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let tmp = path.with_extension("json.tmp");
            if fs::write(&tmp, &json).is_ok() && fs::rename(&tmp, &path).is_err() {
                let _ = fs::write(&path, json);
                let _ = fs::remove_file(&tmp);
            }
        }
    }

    fn load_persisted_from_path(hub: IntegrationHub, path: Result<PathBuf, ShellError>) -> Self {
        if !persist_enabled() {
            return Self::with_integrations(hub);
        }
        if let Ok(path) = path {
            if let Ok(text) = fs::read_to_string(path) {
                if let Ok(p) = serde_json::from_str::<ShellPersistFile>(&text) {
                    let mut state = p.into_state(hub);
                    if lertiva_core::sandbox::macos_embedded_unsigned_daily_driver_active()
                        && state.settings.production_sandbox_enabled
                    {
                        state.settings.production_sandbox_enabled = false;
                    }
                    lertiva_core::sandbox::sync_production_sandbox_process_env(
                        state.settings.production_sandbox_enabled,
                    );
                    shell_settings::sync_privacy_prefs_process_env(&state.settings);
                    shell_settings::sync_autofill_prefs_process_env(&state.settings);
                    shell_settings::sync_performance_prefs_process_env(&state.settings);
                    shell_settings::sync_accessibility_prefs_process_env(&state.settings);
                    shell_settings::sync_language_prefs_process_env(&state.settings);
                    return state;
                }
            }
        }
        Self::with_integrations(hub)
    }

    pub fn load_persisted_for_profile(hub: IntegrationHub, profile_id: &str) -> Self {
        let profile_id = shell_profiles::sanitize_profile_id(profile_id)
            .unwrap_or_else(|_| DEFAULT_PROFILE_ID.to_string());
        let mut state = Self::load_persisted_from_path(hub, persist_path_for_profile(&profile_id));
        state.profile_id = profile_id.clone();
        let arm = arm_session_watchdog(&profile_id);
        state.session_unclean_shutdown = arm.prior_unclean_shutdown;
        state.repair_tab_strip_after_load();
        state.apply_startup_policy();
        if persist_enabled() {
            state.persist_if_enabled();
        }
        state
    }

    /// İkincil pencere: profil paylaşır, oturum dosyası pencere etiketine göre ayrılır.
    pub fn load_persisted_for_window(
        hub: IntegrationHub,
        profile_id: &str,
        window_label: &str,
    ) -> Self {
        let profile_id = shell_profiles::sanitize_profile_id(profile_id)
            .unwrap_or_else(|_| DEFAULT_PROFILE_ID.to_string());
        let mut state =
            Self::load_persisted_from_path(hub, persist_path_for_window(&profile_id, window_label));
        state.profile_id = profile_id;
        state.repair_tab_strip_after_load();
        state.apply_startup_policy();
        if persist_enabled() {
            state.persist_if_enabled_for_window(window_label);
        }
        state
    }

    pub fn fresh_secondary_session(hub: IntegrationHub, profile_id: &str) -> Self {
        let mut state = Self::with_integrations(hub);
        state.profile_id = shell_profiles::sanitize_profile_id(profile_id)
            .unwrap_or_else(|_| DEFAULT_PROFILE_ID.to_string());
        state
    }

    pub fn load_persisted_or_default(hub: IntegrationHub) -> Self {
        Self::load_persisted_for_profile(hub, DEFAULT_PROFILE_ID)
    }

    fn navigate_lertiva(&mut self, raw: &str) -> Result<(), ShellError> {
        let link = parse_lertiva_url(raw).map_err(ShellError::Lertiva)?;
        let response: LertivaResponse = self
            .integrations
            .dispatch_str(raw)
            .map_err(ShellError::Integration)?;
        let active_id = self.active_tab_id;
        let (loc, title) = {
            let tab = self
                .tabs
                .iter_mut()
                .find(|t| t.id == active_id)
                .ok_or(ShellError::NoActiveTab)?;
            tab.title = response.title;
            tab.kind = TabKind::Lertiva {
                link,
                preview_json: response.preview_json,
            };
            tab.render_meta = None;
            (tab.display_location(), tab.title.clone())
        };
        self.record_omnibox_visit(&loc, &title);
        Ok(())
    }
}

/// User omnibox input → navigable HTTPS URL.
fn rewrite_chrome_internal_url(raw: &str) -> Option<String> {
    let lower = raw.trim().to_ascii_lowercase();
    if lower == "chrome://downloads" || lower.starts_with("chrome://downloads/") {
        return Some(shell_settings::PRODUCT_DOWNLOADS_HOME.into());
    }
    if lower == "chrome://history" || lower.starts_with("chrome://history/") {
        return Some(shell_settings::PRODUCT_HISTORY_HOME.into());
    }
    if lower == "chrome://settings/content"
        || lower.starts_with("chrome://settings/content/")
        || lower == "chrome://site-settings"
        || lower.starts_with("chrome://site-settings/")
    {
        return Some(shell_settings::PRODUCT_PERMISSIONS_HOME.into());
    }
    if lower == "chrome://fluidity" || lower.starts_with("chrome://fluidity/") {
        return Some(shell_settings::PRODUCT_FLUIDITY_HOME.into());
    }
    None
}

pub fn normalize_navigation_url(raw: &str) -> Result<Url, ShellError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ShellError::EmptyUrl);
    }
    if let Some(mapped) = rewrite_chrome_internal_url(trimmed) {
        return Ok(parse_url(&mapped)?);
    }
    let with_scheme = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let normalized = if with_scheme
        .split_once("://")
        .is_some_and(|(_, rest)| !rest.is_empty() && !rest.contains('/'))
    {
        format!("{with_scheme}/")
    } else {
        with_scheme
    };
    Ok(parse_url(&normalized)?)
}

/// Strict MVP: block top-level `http://` navigations.
fn policy_check_top_level(url: &Url) -> Result<(), ShellError> {
    if url.scheme == Scheme::Http {
        return Err(ShellError::InsecureNavigationBlocked);
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct TabSummary {
    pub id: u32,
    pub title: String,
    pub location: String,
    pub is_active: bool,
    pub group_id: Option<u32>,
    pub group_label: Option<String>,
    pub group_color: Option<String>,
    pub group_collapsed: Option<bool>,
    pub pinned: bool,
    pub audible: bool,
    #[serde(default)]
    pub audio_muted: bool,
}

/// Chrome tab audio chip; mirrors `ShellState::tab_summary` when UI synthesizes a lone tab row.
pub fn tab_audible_for_chrome(tab: &Tab) -> bool {
    cpf4_tab_advanced::tab_audible(tab)
}

const PERSIST_VERSION: u32 = 39;

fn default_zoom_factor() -> f32 {
    1.0
}

#[derive(Debug, Serialize, Deserialize)]
struct ShellPersistFile {
    version: u32,
    active_tab_id: u32,
    next_id: u32,
    tabs: Vec<PersistedTabV2>,
    #[serde(default)]
    bookmarks: Vec<BookmarkEntry>,
    #[serde(default)]
    bookmark_nodes: Vec<BookmarkNode>,
    #[serde(default)]
    next_bookmark_id: u32,
    #[serde(default)]
    tab_groups: Vec<TabGroup>,
    #[serde(default)]
    next_group_id: u32,
    #[serde(default)]
    downloads: Vec<DownloadItem>,
    #[serde(default)]
    next_download_id: u32,
    #[serde(default)]
    omnibox_history: Vec<OmniboxHistoryEntry>,
    #[serde(default)]
    closed_tabs: Vec<ClosedTabEntry>,
    #[serde(default)]
    site_permissions: Vec<site_permissions::SitePermissionEntry>,
    #[serde(default)]
    shell_settings: ShellSettings,
    #[serde(default)]
    site_zoom: HashMap<String, f32>,
}

#[derive(Debug, Serialize, Deserialize)]
struct PersistedTabV2 {
    id: u32,
    title: String,
    web_url: Option<String>,
    lertiva_url: Option<String>,
    lertiva_preview: Option<String>,
    #[serde(default = "default_zoom_factor")]
    zoom_factor: f32,
    #[serde(default)]
    nav_history_urls: Vec<String>,
    #[serde(default)]
    nav_history_index: usize,
    #[serde(default)]
    group_id: Option<u32>,
    #[serde(default)]
    pinned: bool,
}

impl ShellPersistFile {
    fn from_state(state: &ShellState) -> Self {
        let tabs = state
            .tabs
            .iter()
            .map(|t| match &t.kind {
                TabKind::Web(u) => PersistedTabV2 {
                    id: t.id,
                    title: t.title.clone(),
                    web_url: Some(u.to_string()),
                    lertiva_url: None,
                    lertiva_preview: None,
                    zoom_factor: t.zoom_factor,
                    nav_history_urls: t.nav_history.persist_urls(),
                    nav_history_index: t.nav_history.index,
                    group_id: t.group_id,
                    pinned: t.pinned,
                },
                TabKind::Lertiva { link, preview_json } => PersistedTabV2 {
                    id: t.id,
                    title: t.title.clone(),
                    web_url: None,
                    lertiva_url: Some(link.to_string()),
                    lertiva_preview: Some(preview_json.clone()),
                    zoom_factor: t.zoom_factor,
                    nav_history_urls: Vec::new(),
                    nav_history_index: 0,
                    group_id: t.group_id,
                    pinned: t.pinned,
                },
            })
            .collect();
        Self {
            version: PERSIST_VERSION,
            active_tab_id: state.active_tab_id,
            next_id: state.next_id,
            tabs,
            bookmarks: Vec::new(),
            bookmark_nodes: state.bookmarks.nodes.clone(),
            next_bookmark_id: state.bookmarks.next_id,
            tab_groups: state.tab_groups.clone(),
            next_group_id: state.next_group_id,
            downloads: state.downloads.clone(),
            next_download_id: state.next_download_id,
            omnibox_history: state.omnibox_history.clone(),
            closed_tabs: state.closed_tabs.clone(),
            site_permissions: state.site_permissions.entries.clone(),
            shell_settings: state.settings.clone(),
            site_zoom: state.site_zoom.entries().clone(),
        }
    }

    fn into_state(self, hub: IntegrationHub) -> ShellState {
        if self.version != 1
            && self.version != 2
            && self.version != 3
            && self.version != 4
            && self.version != 5
            && self.version != 6
            && self.version != 7
            && self.version != 8
            && self.version != 9
            && self.version != 10
            && self.version != 11
            && self.version != 12
            && self.version != 13
            && self.version != 14
            && self.version != 15
            && self.version != 16
            && self.version != 17
            && self.version != 18
            && self.version != 19
            && self.version != 20
            && self.version != 21
            && self.version != 22
            && self.version != 23
            && self.version != 24
            && self.version != 25
            && self.version != 26
            && self.version != 27
            && self.version != 28
            && self.version != 29
            && self.version != 30
            && self.version != 31
            && self.version != 32
            && self.version != 33
            && self.version != 34
            && self.version != 35
            && self.version != 36
            && self.version != 37
            && self.version != 38
            && self.version != PERSIST_VERSION
        {
            return ShellState::with_integrations(hub);
        }
        let mut tabs = Vec::new();
        for p in self.tabs {
            let kind = if let Some(url) = p.web_url {
                TabKind::Web(
                    parse_url(&url)
                        .unwrap_or_else(|_| parse_url("https://example.com/").expect("static url")),
                )
            } else if let (Some(raw), Some(preview)) = (p.lertiva_url, p.lertiva_preview) {
                let link = parse_lertiva_url(&raw).unwrap_or_else(|_| {
                    parse_lertiva_url("lertiva://zip/preview/bundle.zip").expect("static")
                });
                TabKind::Lertiva {
                    link,
                    preview_json: preview,
                }
            } else {
                continue;
            };
            let nav_history = match &kind {
                TabKind::Web(u) => {
                    if self.version >= 2 && !p.nav_history_urls.is_empty() {
                        TabNavHistory::restore_from_persist(
                            &p.nav_history_urls,
                            p.nav_history_index,
                            u,
                        )
                    } else {
                        TabNavHistory::reset_with(u.clone())
                    }
                }
                TabKind::Lertiva { .. } => TabNavHistory::default(),
            };
            let zoom_factor = if self.version >= 2 {
                p.zoom_factor.clamp(0.5, 3.0)
            } else {
                1.0
            };
            tabs.push(Tab {
                id: p.id,
                kind,
                title: p.title,
                render_meta: None,
                nav_history,
                zoom_factor,
                find_in_page: TabFindInPage::default(),
                group_id: if self.version >= 3 { p.group_id } else { None },
                pinned: if self.version >= 6 { p.pinned } else { false },
                audio_muted: false,
            });
        }
        if tabs.is_empty() {
            return ShellState::with_integrations(hub);
        }
        let active_tab_id = if tabs.iter().any(|t| t.id == self.active_tab_id) {
            self.active_tab_id
        } else {
            tabs[0].id
        };
        let next_id = self
            .next_id
            .max(tabs.iter().map(|t| t.id).max().unwrap_or(0) + 1);
        let tab_groups = if self.version >= 3 {
            self.tab_groups
        } else {
            Vec::new()
        };
        let next_group_id = if self.version >= 3 {
            self.next_group_id.max(1)
        } else {
            1
        };
        let downloads = if self.version >= 4 {
            self.downloads
        } else {
            Vec::new()
        };
        let next_download_id = if self.version >= 4 {
            self.next_download_id.max(1)
        } else {
            1
        };
        let omnibox_history = if self.version >= 5 {
            self.omnibox_history
        } else {
            Vec::new()
        };
        let closed_tabs = if self.version >= 7 {
            self.closed_tabs
        } else {
            Vec::new()
        };
        let bookmarks = if self.version >= 8 {
            bookmarks::BookmarkStore {
                nodes: self.bookmark_nodes,
                next_id: self.next_bookmark_id.max(1),
            }
        } else {
            bookmarks::BookmarkStore::from_legacy(&self.bookmarks)
        };
        let site_permissions = if self.version >= 9 {
            SitePermissionsStore {
                entries: self.site_permissions,
            }
        } else {
            SitePermissionsStore::default()
        };
        let settings = if self.version >= 10 {
            self.shell_settings
        } else {
            ShellSettings::default()
        };
        let site_zoom = if self.version >= 14 {
            site_zoom::SiteZoomStore::from_entries(self.site_zoom)
        } else {
            site_zoom::SiteZoomStore::default()
        };
        ShellState {
            tabs,
            active_tab_id,
            integrations: hub,
            bookmarks,
            tab_groups,
            downloads,
            omnibox_history,
            closed_tabs,
            site_permissions,
            site_zoom,
            settings,
            profile_id: DEFAULT_PROFILE_ID.into(),
            session_unclean_shutdown: false,
            next_id,
            next_group_id,
            next_download_id,
        }
    }
}

fn persist_enabled() -> bool {
    match std::env::var("LERTIVAINT_SHELL_PERSIST") {
        Ok(v) if v == "0" || v.eq_ignore_ascii_case("false") || v.eq_ignore_ascii_case("off") => {
            false
        }
        Ok(_) => true,
        Err(_) => true, // B2: varsayılan açık; kullanıcı `LERTIVAINT_SHELL_PERSIST=off` ile kapatır
    }
}

pub(crate) fn config_base_dir() -> Result<PathBuf, ShellError> {
    #[cfg(target_os = "windows")]
    {
        if let Ok(app) = std::env::var("APPDATA") {
            return Ok(PathBuf::from(app));
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return Ok(PathBuf::from(home).join("Library/Application Support"));
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        return Ok(PathBuf::from(xdg));
    }
    if let Ok(home) = std::env::var("HOME") {
        return Ok(PathBuf::from(home).join(".config"));
    }
    Err(ShellError::PersistPathUnavailable)
}

/// S19 — profil başına kalıcı durum (`LERTIVAINT_SHELL_STATE` tüm profili geçersiz kılar).
pub fn persist_path_for_profile(profile_id: &str) -> Result<PathBuf, ShellError> {
    let id = shell_profiles::sanitize_profile_id(profile_id)
        .unwrap_or_else(|_| DEFAULT_PROFILE_ID.to_string());
    if id == DEFAULT_PROFILE_ID {
        if let Ok(p) = std::env::var("LERTIVAINT_SHELL_STATE") {
            return Ok(PathBuf::from(p));
        }
    }
    Ok(config_base_dir()?
        .join("lertivaint")
        .join("profiles")
        .join(id)
        .join("shell-state.json"))
}

/// CPF-4R-6 — ikincil pencere persist yolu (primary ile ayrı dosya).
pub fn persist_path_for_window(
    profile_id: &str,
    window_label: &str,
) -> Result<PathBuf, ShellError> {
    if !cpf4r6_windows::is_secondary_window_label(window_label) {
        return persist_path_for_profile(profile_id);
    }
    let id = shell_profiles::sanitize_profile_id(profile_id)
        .unwrap_or_else(|_| DEFAULT_PROFILE_ID.to_string());
    Ok(config_base_dir()?
        .join("lertivaint")
        .join("profiles")
        .join(id)
        .join("windows")
        .join(window_label)
        .join("shell-state.json"))
}

/// S6 — platform varsayılan indirme dizini (ayar/env öncesi).
pub fn default_download_dir() -> Result<PathBuf, ShellError> {
    Ok(config_base_dir()?.join("lertivaint").join("downloads"))
}

/// S6 — Tauri yazma hedefi (`LERTIVAINT_DOWNLOADS` ile override).
pub fn download_dir() -> Result<PathBuf, ShellError> {
    if let Ok(p) = std::env::var("LERTIVAINT_DOWNLOADS") {
        return Ok(PathBuf::from(p));
    }
    default_download_dir()
}

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum ShellError {
    #[error("empty URL")]
    EmptyUrl,
    #[error("no active tab")]
    NoActiveTab,
    #[error("tab not found")]
    TabNotFound,
    #[error("cannot close the last tab")]
    LastTab,
    #[error("shell state path unavailable")]
    PersistPathUnavailable,
    #[error("insecure top-level navigation blocked in strict mode")]
    InsecureNavigationBlocked,
    #[error("maximum tab count reached")]
    TabLimitReached,
    #[error("history boundary")]
    HistoryBoundary,
    #[error("bookmark already exists")]
    BookmarkDuplicate,
    #[error("bookmark not found")]
    BookmarkNotFound,
    #[error("bookmark title empty")]
    InvalidBookmarkTitle,
    #[error("bookmark folder not found")]
    BookmarkFolderNotFound,
    #[error("bookmark is a folder")]
    BookmarkIsFolder,
    #[error("tab group not found")]
    TabGroupNotFound,
    #[error("tab group label empty")]
    InvalidTabGroupLabel,
    #[error("download not found")]
    DownloadNotFound,
    #[error("download is not openable")]
    DownloadNotOpenable,
    #[error("download is not retryable")]
    DownloadNotRetryable,
    #[error("download cannot be cancelled")]
    DownloadNotCancellable,
    #[error("cannot reorder across pin boundary")]
    InvalidTabReorder,
    #[error("no recently closed tabs")]
    NoClosedTabs,
    #[error("browsing history entry not found")]
    BrowsingHistoryEntryNotFound,
    #[error("invalid site origin")]
    InvalidSiteOrigin,
    #[error("invalid homepage url")]
    InvalidHomepageUrl,
    #[error("invalid download directory")]
    InvalidDownloadDirectory,
    #[error("download destination required when ask-where-to-save is enabled")]
    DownloadDestinationRequired,
    #[error("invalid profile id")]
    InvalidProfileId,
    #[error("profile not found")]
    ProfileNotFound,
    #[error("profile label empty")]
    ProfileLabelEmpty,
    #[error("cannot delete this profile")]
    ProfileDeleteForbidden,
    #[error("invalid profile color")]
    InvalidProfileColor,
    #[error("invalid zoom factor")]
    InvalidZoomFactor,
    #[error(transparent)]
    Net(#[from] lertiva_net::ParseError),
    #[error(transparent)]
    Lertiva(#[from] lertiva_bridge::LertivaParseError),
    #[error(transparent)]
    Integration(#[from] lertiva_bridge::IntegrationError),
    #[error("persist: {0}")]
    Persist(String),
}

impl From<std::io::Error> for ShellError {
    fn from(value: std::io::Error) -> Self {
        ShellError::Persist(value.to_string())
    }
}

impl From<tab_strip::TabStripError> for ShellError {
    fn from(value: tab_strip::TabStripError) -> Self {
        match value {
            tab_strip::TabStripError::TabNotFound => ShellError::TabNotFound,
            tab_strip::TabStripError::PinBoundary => ShellError::InvalidTabReorder,
        }
    }
}

/// Serialize env-mutating shell gates (W17 kill→restore + unit tests).
pub(crate) static SHELL_TEST_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
thread_local! {
    static SHELL_TEST_ENV_LOCK_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// `with_isolated_shell_test_env` aynı thread’de kilidi zaten tutuyor (W17 nested gate).
#[cfg(test)]
pub(crate) fn shell_test_env_lock_nested() -> bool {
    SHELL_TEST_ENV_LOCK_DEPTH.with(|d| d.get() > 0)
}

#[cfg(not(test))]
pub(crate) fn shell_test_env_lock_nested() -> bool {
    false
}

/// Program gate tests — izole XDG + `LERTIVAINT_SHELL_STATE` yok (cpf4r4/cpf4r6 persist).
#[cfg(test)]
pub(crate) fn with_isolated_shell_test_env(f: impl FnOnce()) {
    let _g = SHELL_TEST_ENV_LOCK.lock().expect("env lock");
    SHELL_TEST_ENV_LOCK_DEPTH.with(|d| d.set(d.get() + 1));
    let td = std::env::temp_dir().join(format!("shell-test-env-{}", std::process::id()));
    let _env = ShellTestEnvScratch::new(&td);
    f();
    let _ = std::fs::remove_dir_all(td);
    SHELL_TEST_ENV_LOCK_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
}

/// Scratch XDG (+ cleared HOME/state); drops restore prior env.
#[cfg(test)]
pub(crate) struct ShellTestEnvScratch {
    xdg: Option<String>,
    home: Option<String>,
    shell_state: Option<String>,
}

#[cfg(test)]
impl ShellTestEnvScratch {
    pub fn new(scratch: &std::path::Path) -> Self {
        let guard = Self {
            xdg: std::env::var("XDG_CONFIG_HOME").ok(),
            home: std::env::var("HOME").ok(),
            shell_state: std::env::var("LERTIVAINT_SHELL_STATE").ok(),
        };
        std::env::set_var("XDG_CONFIG_HOME", scratch);
        std::env::remove_var("HOME");
        std::env::remove_var("LERTIVAINT_SHELL_STATE");
        guard
    }
}

#[cfg(test)]
impl Drop for ShellTestEnvScratch {
    fn drop(&mut self) {
        match self.xdg.take() {
            Some(v) => std::env::set_var("XDG_CONFIG_HOME", v),
            None => std::env::remove_var("XDG_CONFIG_HOME"),
        }
        match self.home.take() {
            Some(v) => std::env::set_var("HOME", v),
            None => std::env::remove_var("HOME"),
        }
        match self.shell_state.take() {
            Some(v) => std::env::set_var("LERTIVAINT_SHELL_STATE", v),
            None => std::env::remove_var("LERTIVAINT_SHELL_STATE"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SHELL_TEST_ENV_LOCK as ENV_LOCK;

    fn settings_fieldset_bounds(html: &str, fieldset_id: &str) -> (usize, usize) {
        let needle = format!(r#"id="{fieldset_id}""#);
        let group_start = html
            .find(&needle)
            .unwrap_or_else(|| panic!("missing fieldset {needle}"));
        let group_end = html[group_start..]
            .find("</fieldset>")
            .expect("fieldset end")
            + group_start;
        (group_start, group_end)
    }

    #[test]
    fn smoke_open_example_com() {
        let mut shell = ShellState::new();
        shell.navigate_active("example.com").unwrap();
        let tab = shell.active_tab().unwrap();
        let TabKind::Web(url) = &tab.kind else {
            panic!("expected web tab");
        };
        assert_eq!(url.host, "example.com");
        assert_eq!(url.to_string(), "https://example.com/");
    }

    #[test]
    fn normalizes_bare_host() {
        let u = normalize_navigation_url("example.org").unwrap();
        assert!(u.to_string().starts_with("https://"));
    }

    #[test]
    fn lertiva_zip_navigation() {
        let hub = lertiva_integration_bootstrap::default_hub();
        let mut shell = ShellState::with_integrations(hub);
        shell
            .navigate_active("lertiva://zip/preview/bundle.zip")
            .unwrap();
        let tab = shell.active_tab().unwrap();
        let TabKind::Lertiva { preview_json, .. } = &tab.kind else {
            panic!("expected lertiva tab");
        };
        assert!(preview_json.contains("bundle.zip"));
    }

    #[test]
    fn tabs_close_and_activate() {
        let mut shell = ShellState::new();
        let second = shell.new_tab("https://example.org/").unwrap();
        shell.activate_tab(second).unwrap();
        assert_eq!(shell.active_tab_id, second);
        shell.close_tab(second).unwrap();
        assert_eq!(shell.tabs.len(), 1);
        assert_eq!(shell.active_tab_id, 1);
    }

    #[test]
    fn cannot_close_last_tab() {
        let mut shell = ShellState::new();
        assert_eq!(shell.close_tab(1), Err(ShellError::LastTab));
    }

    #[test]
    fn refresh_web_clears_render_meta() {
        let mut shell = ShellState::new();
        shell.tabs[0].render_meta = Some(TabRenderMeta::default());
        shell.refresh_active().unwrap();
        assert!(shell.active_tab().unwrap().render_meta.is_none());
    }

    #[test]
    fn ud25_document_title_from_render_meta() {
        let mut shell = ShellState::new();
        shell.tabs[0].render_meta = Some(TabRenderMeta {
            document_title: "Example Domain".into(),
            ..TabRenderMeta::default()
        });
        shell
            .set_active_render_meta(shell.tabs[0].render_meta.clone().unwrap())
            .unwrap();
        assert_eq!(shell.tabs[0].title, "Example Domain");
        assert_eq!(
            shell.active_document_title().as_deref(),
            Some("Example Domain")
        );
    }

    #[test]
    fn set_tab_render_meta_writes_inactive_tab() {
        let mut shell = ShellState::new();
        let second = shell.new_tab("https://example.org/").unwrap();
        shell.activate_tab(1).unwrap();
        assert_eq!(shell.active_tab_id, 1);
        let meta = TabRenderMeta {
            osr_checksum_hex: "tab-two-only".into(),
            ..TabRenderMeta::default()
        };
        shell.set_tab_render_meta(second, meta).unwrap();
        assert_eq!(
            shell
                .tabs
                .iter()
                .find(|t| t.id == second)
                .unwrap()
                .render_meta
                .as_ref()
                .unwrap()
                .osr_checksum_hex,
            "tab-two-only"
        );
        assert!(shell.active_tab().unwrap().render_meta.is_none());
    }

    #[test]
    fn ud23_tab_keeps_render_meta_on_activate() {
        let mut shell = ShellState::new();
        let second = shell.new_tab("https://example.org/").unwrap();
        shell.tabs[0].render_meta = Some(TabRenderMeta {
            osr_checksum_hex: "cached-tab-1".into(),
            ..TabRenderMeta::default()
        });
        shell.activate_tab(second).unwrap();
        shell.activate_tab(1).unwrap();
        assert_eq!(
            shell.active_render_meta_cached().unwrap().osr_checksum_hex,
            "cached-tab-1"
        );
    }

    #[test]
    fn b10_active_tabs_query_snapshot() {
        let mut shell = ShellState::new();
        shell
            .navigate_active("https://b10-shell.example/page")
            .unwrap();
        let (id, url) = shell.active_tabs_query_snapshot().unwrap();
        assert_eq!(id, shell.active_tab_id);
        assert!(url.contains("b10-shell.example"));
    }

    #[test]
    fn c2_bookmark_bar_persist_roundtrip() {
        let mut shell = ShellState::new();
        shell.navigate_active("https://example.org/path").unwrap();
        shell.tabs[0].title = "Org".into();
        let bm = shell.add_bookmark_active_tab().unwrap();
        assert_eq!(bm.url, "https://example.org/path");
        assert_eq!(
            shell.add_bookmark_active_tab(),
            Err(ShellError::BookmarkDuplicate)
        );
        shell.navigate_bookmark(0).unwrap();
        assert!(shell
            .active_tab()
            .unwrap()
            .display_location()
            .contains("example.org"));
        let snapshot = ShellPersistFile::from_state(&shell);
        let restored = snapshot.into_state(IntegrationHub::new());
        assert_eq!(restored.bookmark_entries().len(), 1);
        assert_eq!(restored.bookmark_entries()[0].title, "Org");
    }

    #[test]
    fn s1_bookmark_bar_status_matches_store() {
        let mut shell = ShellState::new();
        shell.navigate_active("https://example.org/").unwrap();
        shell.tabs[0].title = "Org".into();
        shell.add_bookmark_active_tab().unwrap();
        let bar = shell.bookmark_bar_status();
        assert!(bar.bar_visible);
        assert_eq!(bar.item_count, 1);
        assert_eq!(bar.items[0].url.as_deref(), Some("https://example.org/"));
        assert_eq!(bar.items[0].title, "Org");
    }

    #[test]
    fn s1_bookmark_remove_and_rename_persist() {
        let mut shell = ShellState::new();
        shell.navigate_active("https://a.example/").unwrap();
        shell.tabs[0].title = "A".into();
        shell.add_bookmark_active_tab().unwrap();
        shell.rename_bookmark(0, "Alpha").expect("rename");
        assert_eq!(shell.bookmark_entries()[0].title, "Alpha");
        assert_eq!(
            shell.rename_bookmark(0, "  "),
            Err(ShellError::InvalidBookmarkTitle)
        );
        shell.remove_bookmark(0).unwrap();
        assert!(shell.bookmark_entries().is_empty());
        let snapshot = ShellPersistFile::from_state(&shell);
        let restored = snapshot.into_state(IntegrationHub::new());
        assert!(restored.bookmark_entries().is_empty());
    }

    #[test]
    fn embedded_chrome_page_back_at_boundary_goes_home() {
        let mut shell = ShellState::new();
        let history = parse_url(shell_settings::PRODUCT_HISTORY_HOME).unwrap();
        let tab = shell
            .tabs
            .iter_mut()
            .find(|t| t.id == shell.active_tab_id)
            .unwrap();
        tab.nav_history = TabNavHistory::reset_with(history.clone());
        tab.kind = TabKind::Web(history);
        assert!(!shell.active_can_go_back());
        shell.go_back_active().unwrap();
        let loc = shell.active_tab().unwrap().display_location();
        assert!(is_product_newtab_url(&loc));
    }

    #[test]
    fn s2_session_nav_history_and_zoom_persist() {
        let mut shell = ShellState::new();
        shell.navigate_active("https://example.com/").unwrap();
        shell.navigate_active("https://example.org/").unwrap();
        shell.go_back_active().unwrap();
        shell.set_active_zoom(1.5).unwrap();
        assert!(shell.active_can_go_forward());
        let snapshot = ShellPersistFile::from_state(&shell);
        assert_eq!(snapshot.version, PERSIST_VERSION);
        let restored = snapshot.into_state(IntegrationHub::new());
        let tab = restored.active_tab().unwrap();
        let TabKind::Web(url) = &tab.kind else {
            panic!("web tab");
        };
        assert_eq!(url.host, "example.com");
        assert!(restored.active_can_go_forward());
        assert!((tab.zoom_factor - 1.5).abs() < f32::EPSILON);
        let snap = restored.session_restore_snapshot();
        assert_eq!(snap.persist_version, PERSIST_VERSION);
        assert!(snap.nav_history_entries >= 2);
    }

    #[test]
    fn s6_download_queue_persist_and_shelf() {
        let mut shell = ShellState::new();
        shell
            .navigate_active("https://example.com/sample.txt")
            .unwrap();
        let tab_id = shell.active_tab().unwrap().id;
        let item = shell.queue_download("https://example.com/sample.txt", "sample.txt", tab_id);
        assert_eq!(item.state, DownloadState::Queued);
        shell
            .mark_download_complete(item.id, "/tmp/sample.txt".into(), 42)
            .unwrap();
        let shelf = shell.download_shelf_status();
        assert_eq!(shelf.item_count, 1);
        assert_eq!(shelf.items[0].bytes_written, 42);
        let snapshot = ShellPersistFile::from_state(&shell);
        assert_eq!(snapshot.version, PERSIST_VERSION);
        let restored = snapshot.into_state(IntegrationHub::new());
        assert_eq!(restored.downloads.len(), 1);
        assert_eq!(restored.downloads[0].filename, "sample.txt");
        shell.remove_download(item.id).unwrap();
        assert!(shell.download_shelf_status().items.is_empty());
    }

    #[test]
    fn s14_history_and_permissions_persist_v9() {
        let mut shell = ShellState::new();
        shell
            .navigate_active("https://history.example/page")
            .unwrap();
        shell.tabs[0].title = "Hist".into();
        let status = shell.browsing_history_status("", 20);
        assert!(!status.entries.is_empty());
        shell
            .set_site_permission(
                "https://history.example",
                SitePermissionKind::Javascript,
                SitePermissionDecision::Block,
            )
            .unwrap();
        let panel = shell.site_permissions_panel();
        assert_eq!(
            panel.active_origin.as_deref(),
            Some("https://history.example")
        );
        assert_eq!(panel.override_count, 1);
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert_eq!(snap.site_permissions.len(), 1);
        let mut restored = snap.into_state(IntegrationHub::new());
        assert_eq!(restored.site_permissions_panel().override_count, 1);
        restored
            .remove_browsing_history_entry("https://history.example/page")
            .unwrap();
        assert!(restored.browsing_history_status("", 20).entries.is_empty());
    }

    #[test]
    fn s13_bookmark_folder_persist_v8() {
        let mut shell = ShellState::new();
        let folder = shell.create_bookmark_folder(None, "Reading").unwrap();
        shell.navigate_active("https://news.example/").unwrap();
        shell.tabs[0].title = "News".into();
        shell
            .add_bookmark_active_tab_in_folder(Some(folder))
            .unwrap();
        assert_eq!(
            shell.add_bookmark_active_tab(),
            Err(ShellError::BookmarkDuplicate)
        );
        shell.navigate_active("https://other.example/").unwrap();
        shell.add_bookmark_active_tab().unwrap();
        let bar = shell.bookmark_bar_status();
        assert_eq!(bar.item_count, 2);
        assert_eq!(bar.items[0].kind, "folder");
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert_eq!(snap.bookmark_nodes.len(), 3);
        let mut restored = snap.into_state(IntegrationHub::new());
        let kids = restored.bookmark_folder_children(folder).unwrap();
        assert_eq!(kids.len(), 1);
        restored.navigate_bookmark_by_id(kids[0].id).unwrap();
        assert!(restored
            .active_tab()
            .unwrap()
            .display_location()
            .contains("news.example"));
    }

    #[test]
    fn s12_reopen_closed_tab_persist() {
        let hub = IntegrationHub::new();
        let mut shell = ShellState::with_integrations(hub);
        let second = shell
            .new_tab("https://closed-tab.example/")
            .expect("new tab");
        shell.activate_tab(second).unwrap();
        shell.close_tab(second).unwrap();
        assert_eq!(shell.tabs.len(), 1);
        assert_eq!(shell.closed_tabs_status().count, 1);
        let reopened = shell.reopen_closed_tab().unwrap();
        assert_eq!(shell.tabs.len(), 2);
        assert_eq!(shell.active_tab_id, reopened);
        assert!(shell
            .active_tab()
            .is_some_and(|t| t.display_location().contains("closed-tab.example")));
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snapshot: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snapshot.version, PERSIST_VERSION);
        assert_eq!(snapshot.closed_tabs.len(), 0);
        let restored = snapshot.into_state(IntegrationHub::new());
        assert_eq!(restored.closed_tabs_status().count, 0);
        assert_eq!(restored.tabs.len(), 2);
    }

    #[test]
    fn p3_repair_tab_strip_dedupes_ids_and_caps_count() {
        let hub = IntegrationHub::new();
        let mut shell = ShellState::with_integrations(hub);
        while shell.tabs.len() < MAX_TABS_DEFAULT {
            shell
                .new_tab(&format!("https://example-{}/", shell.tabs.len()))
                .expect("new tab");
        }
        let duplicate = shell.tabs[0].clone();
        shell.tabs.push(duplicate);
        assert_eq!(shell.tabs.len(), MAX_TABS_DEFAULT + 1);
        shell.repair_tab_strip_after_load();
        assert_eq!(shell.tabs.len(), MAX_TABS_DEFAULT);
        let ids: HashMap<u32, ()> = shell.tabs.iter().map(|t| (t.id, ())).collect();
        assert_eq!(ids.len(), shell.tabs.len());
        assert!(shell.tabs.iter().any(|t| t.id == shell.active_tab_id));
    }

    #[test]
    fn s18_startup_homepage_clears_tabs_on_load() {
        let hub = IntegrationHub::new();
        let mut shell = ShellState::with_integrations(hub);
        shell.new_tab("https://session-a.example/").expect("tab a");
        shell.new_tab("https://session-b.example/").expect("tab b");
        assert_eq!(shell.tabs.len(), 3);
        let mut settings = shell.shell_settings();
        settings.homepage_url = "https://startup-home.example/".into();
        settings.startup_mode = ShellStartupMode::OpenHomepage;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        let mut loaded = snap.into_state(IntegrationHub::new());
        loaded.apply_startup_policy();
        assert_eq!(loaded.tabs.len(), 1);
        assert!(loaded
            .active_tab()
            .is_some_and(|t| t.display_location().contains("startup-home.example")));
    }

    #[test]
    fn s19_profiles_isolated_persist_paths() {
        let _g = ENV_LOCK.lock().unwrap();
        let base = std::env::temp_dir().join(format!("lertiva-s19-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let _env = ShellTestEnvScratch::new(&base);
        std::env::remove_var("LERTIVAINT_SHELL_PERSIST");

        let work_id = format!("work-{}", std::process::id());
        assert_ne!(
            persist_path_for_profile("default").unwrap(),
            persist_path_for_profile(&work_id).unwrap()
        );

        let mut a = ShellState::load_persisted_for_profile(IntegrationHub::new(), "default");
        let mut a_settings = a.shell_settings();
        a_settings.startup_mode = ShellStartupMode::RestoreLastSession;
        a.update_shell_settings(a_settings).unwrap();
        a.navigate_active("https://profile-a.example/").unwrap();
        a.persist_if_enabled();

        let mut b = ShellState::load_persisted_for_profile(IntegrationHub::new(), &work_id);
        let mut b_settings = b.shell_settings();
        b_settings.startup_mode = ShellStartupMode::RestoreLastSession;
        b.update_shell_settings(b_settings).unwrap();
        b.new_tab("https://profile-b.example/").unwrap();
        b.persist_if_enabled();

        let reload_a = ShellState::load_persisted_for_profile(IntegrationHub::new(), "default");
        assert_eq!(reload_a.tabs.len(), 1);
        assert!(reload_a
            .active_tab()
            .is_some_and(|t| t.display_location().contains("profile-a.example")));
        let reload_b = ShellState::load_persisted_for_profile(IntegrationHub::new(), &work_id);
        assert_eq!(reload_b.tabs.len(), 2);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn s18_startup_restore_keeps_tabs() {
        let mut shell = ShellState::new();
        shell.new_tab("https://keep.example/").unwrap();
        assert_eq!(shell.tabs.len(), 2);
        let mut settings = shell.shell_settings();
        settings.startup_mode = ShellStartupMode::RestoreLastSession;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        let mut loaded = snap.into_state(IntegrationHub::new());
        loaded.apply_startup_policy();
        assert_eq!(loaded.tabs.len(), 2);
    }

    #[test]
    fn s17_download_directory_settings_persist_v11() {
        std::env::remove_var("LERTIVAINT_DOWNLOADS");
        let mut shell = ShellState::new();
        let dir = std::env::temp_dir().join("lertiva-s17-dl");
        let _ = std::fs::remove_dir_all(&dir);
        let mut settings = shell.shell_settings();
        settings.download_directory = dir.display().to_string();
        shell.update_shell_settings(settings).unwrap();
        let resolved = shell.resolve_download_directory().unwrap();
        assert_eq!(resolved, dir);
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert_eq!(
            snap.shell_settings.download_directory,
            dir.display().to_string()
        );
        let restored = snap.into_state(IntegrationHub::new());
        assert_eq!(restored.resolve_download_directory().unwrap(), dir);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn s16_settings_persist_v10() {
        let mut shell = ShellState::new();
        let settings = ShellSettings {
            search_engine: SearchEngine::DuckDuckGo,
            homepage_url: "https://start.example/".into(),
            bookmark_bar_visible: false,
            ..Default::default()
        };
        shell.update_shell_settings(settings.clone()).unwrap();
        let url =
            shell_settings::resolve_omnibox_input(&shell.shell_settings(), "lertiva docs").unwrap();
        assert!(url.to_string().contains("duckduckgo.com"));
        assert!(!shell.bookmark_bar_status().bar_visible);
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert_eq!(snap.shell_settings.search_engine, SearchEngine::DuckDuckGo);
        let restored = snap.into_state(IntegrationHub::new());
        assert_eq!(restored.shell_settings(), settings);
        let home = shell_settings::resolve_omnibox_input(&restored.shell_settings(), "").unwrap();
        assert!(home.to_string().contains("start.example"));
    }

    #[test]
    fn s22_site_zoom_remembered_persist_v14() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.remember_site_zoom = true;
        settings.default_zoom_factor = 1.0;
        shell.update_shell_settings(settings).unwrap();
        shell
            .navigate_active("https://zoom-site-a.example/")
            .unwrap();
        shell.set_active_zoom(1.5).unwrap();
        shell
            .navigate_active("https://zoom-site-b.example/")
            .unwrap();
        assert!((shell.active_zoom_factor() - 1.0).abs() < f32::EPSILON);
        shell
            .navigate_active("https://zoom-site-a.example/")
            .unwrap();
        assert!((shell.active_zoom_factor() - 1.5).abs() < f32::EPSILON);
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(snap.site_zoom.contains_key("https://zoom-site-a.example"));
        let restored = snap.into_state(IntegrationHub::new());
        let active = restored
            .tabs
            .iter()
            .find(|t| t.id == restored.active_tab_id)
            .expect("active tab");
        assert!((active.zoom_factor - 1.5).abs() < f32::EPSILON);
    }

    #[test]
    fn s23_home_button_navigate_home_persist_v15() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.homepage_url = "https://home-s23.example/".into();
        settings.show_home_button = true;
        shell.update_shell_settings(settings).unwrap();
        shell
            .navigate_active("https://away-from-home.example/")
            .unwrap();
        shell.navigate_home_active().unwrap();
        let active = shell.active_tab().expect("active tab");
        assert!(active.display_location().contains("home-s23.example"));
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(snap.shell_settings.show_home_button);
        let restored = snap.into_state(IntegrationHub::new());
        assert!(restored.shell_settings().show_home_button);
    }

    #[test]
    fn s24_remember_site_zoom_off_clears_store_persist_v16() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.remember_site_zoom = true;
        settings.default_zoom_factor = 1.0;
        shell.update_shell_settings(settings).unwrap();
        shell
            .navigate_active("https://zoom-clear-a.example/")
            .unwrap();
        shell.set_active_zoom(1.75).unwrap();
        let warm = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let warm_snap: ShellPersistFile = serde_json::from_str(&warm).unwrap();
        assert!(!warm_snap.site_zoom.is_empty());
        let mut off = shell.shell_settings();
        off.remember_site_zoom = false;
        shell.update_shell_settings(off).unwrap();
        shell
            .navigate_active("https://zoom-clear-a.example/")
            .unwrap();
        assert!((shell.active_zoom_factor() - 1.0).abs() < f32::EPSILON);
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(snap.site_zoom.is_empty());
        assert!(!snap.shell_settings.remember_site_zoom);
    }

    #[test]
    fn s25_ask_where_to_save_download_path_persist_v17() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.ask_where_to_save_each_time = true;
        shell.update_shell_settings(settings).unwrap();
        let err = shell
            .plan_download_path("file.bin", "https://dl.example/a", None)
            .unwrap_err();
        assert!(matches!(err, ShellError::DownloadDestinationRequired));
        let path = shell
            .plan_download_path(
                "file.bin",
                "https://dl.example/a",
                Some("/tmp/lertiva-s25-test/file.bin"),
            )
            .unwrap();
        assert_eq!(
            path,
            std::path::PathBuf::from("/tmp/lertiva-s25-test/file.bin")
        );
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(snap.shell_settings.ask_where_to_save_each_time);
    }

    #[test]
    fn s26_home_keyboard_shortcut_setting_persist_v18() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.home_keyboard_shortcut = false;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(!snap.shell_settings.home_keyboard_shortcut);
    }

    #[test]
    fn s36_chrome_p3_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P3_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p3-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P3_MERGE.md")).expect("p3 merge");
        assert!(merge.contains("#608"));
        assert!(merge.contains("cursor/shell-chrome-p3-s35-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s27_chrome_p2_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P2_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p2-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P2_MERGE.md")).expect("p2 merge");
        assert!(merge.contains("#599"));
        assert!(merge.contains("cursor/shell-chrome-p2-s26-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s28_downloads_shelf_shortcut_persist_v19() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.downloads_shelf_keyboard_shortcut = false;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(!snap.shell_settings.downloads_shelf_keyboard_shortcut);
    }

    #[test]
    fn s29_openable_download_path_persist_v20() {
        let mut shell = ShellState::new();
        let item = shell
            .queue_download("https://dl.example/x.bin", "x.bin", shell.active_tab_id)
            .clone();
        assert!(matches!(
            shell.openable_download_path(item.id),
            Err(ShellError::DownloadNotOpenable)
        ));
        shell
            .mark_download_complete(item.id, "/tmp/s29-x.bin".into(), 4)
            .unwrap();
        assert_eq!(
            shell.openable_download_path(item.id).unwrap(),
            std::path::PathBuf::from("/tmp/s29-x.bin")
        );
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
    }

    #[test]
    fn s30_show_in_folder_download_path_persist_v21() {
        let mut shell = ShellState::new();
        let item = shell
            .queue_download("https://dl.example/y.bin", "y.bin", shell.active_tab_id)
            .clone();
        assert!(matches!(
            shell.show_in_folder_download_path(item.id),
            Err(ShellError::DownloadNotOpenable)
        ));
        shell
            .mark_download_complete(item.id, "/tmp/s30-y.bin".into(), 8)
            .unwrap();
        assert_eq!(
            shell.show_in_folder_download_path(item.id).unwrap(),
            std::path::PathBuf::from("/tmp/s30-y.bin")
        );
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
    }

    #[test]
    fn s31_copyable_download_path_persist_v22() {
        let mut shell = ShellState::new();
        let item = shell
            .queue_download("https://dl.example/z.bin", "z.bin", shell.active_tab_id)
            .clone();
        assert!(matches!(
            shell.copyable_download_path(item.id),
            Err(ShellError::DownloadNotOpenable)
        ));
        shell
            .mark_download_complete(item.id, "/tmp/s31-z.bin".into(), 12)
            .unwrap();
        assert_eq!(
            shell.copyable_download_path(item.id).unwrap(),
            std::path::PathBuf::from("/tmp/s31-z.bin")
        );
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
    }

    #[test]
    fn s32_history_keyboard_shortcut_persist_v23() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.history_keyboard_shortcut = false;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(!snap.shell_settings.history_keyboard_shortcut);
    }

    #[test]
    fn s33_clear_completed_downloads_persist_v24() {
        let mut shell = ShellState::new();
        let tab_id = shell.active_tab_id;
        let a = shell.queue_download("https://a", "a.bin", tab_id).id;
        let b = shell.queue_download("https://b", "b.bin", tab_id).id;
        let c = shell.queue_download("https://c", "c.bin", tab_id).id;
        shell.mark_download_complete(a, "/tmp/a".into(), 1).unwrap();
        shell.mark_download_complete(b, "/tmp/b".into(), 1).unwrap();
        shell.mark_download_failed(c, "net").unwrap();
        assert_eq!(shell.clear_completed_downloads(), 2);
        let states: Vec<_> = shell
            .download_shelf_status()
            .items
            .iter()
            .map(|d| d.state.clone())
            .collect();
        assert_eq!(states, vec![DownloadState::Failed]);
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert_eq!(snap.downloads.len(), 1);
    }

    #[test]
    fn s34_clear_failed_downloads_persist_v25() {
        let mut shell = ShellState::new();
        let tab_id = shell.active_tab_id;
        let ok_id = shell.queue_download("https://ok", "ok.bin", tab_id).id;
        let fail_a = shell.queue_download("https://a", "a.bin", tab_id).id;
        let fail_b = shell.queue_download("https://b", "b.bin", tab_id).id;
        shell
            .mark_download_complete(ok_id, "/tmp/ok".into(), 1)
            .unwrap();
        shell.mark_download_failed(fail_a, "timeout").unwrap();
        shell.mark_download_failed(fail_b, "reset").unwrap();
        assert_eq!(shell.clear_failed_downloads(), 2);
        assert_eq!(shell.download_shelf_status().items.len(), 1);
        assert_eq!(
            shell.download_shelf_status().items[0].state,
            DownloadState::Complete
        );
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
    }

    #[test]
    fn s35_site_permissions_keyboard_shortcut_persist_v26() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.site_permissions_keyboard_shortcut = false;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(!snap.shell_settings.site_permissions_keyboard_shortcut);
    }

    #[test]
    fn s37_clear_pending_downloads_persist_v27() {
        let mut shell = ShellState::new();
        let tab_id = shell.active_tab_id;
        let queued = shell.queue_download("https://q", "q.bin", tab_id).id;
        let active = shell.queue_download("https://a", "a.bin", tab_id).id;
        let done = shell.queue_download("https://d", "d.bin", tab_id).id;
        shell.mark_download_in_progress(active).unwrap();
        shell
            .mark_download_complete(done, "/tmp/d.bin".into(), 3)
            .unwrap();
        assert_eq!(shell.clear_pending_downloads(), 2);
        let states: Vec<_> = shell
            .download_shelf_status()
            .items
            .iter()
            .map(|d| d.state.clone())
            .collect();
        assert_eq!(states, vec![DownloadState::Complete]);
        assert!(states.iter().all(|s| *s != DownloadState::Queued));
        let _ = queued;
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
    }

    #[test]
    fn s38_retry_failed_download_persist_v28() {
        let mut shell = ShellState::new();
        let tab_id = shell.active_tab_id;
        let item = shell
            .queue_download("https://retry.example/f.bin", "f.bin", tab_id)
            .clone();
        assert!(matches!(
            shell.retry_failed_download(item.id),
            Err(ShellError::DownloadNotRetryable)
        ));
        shell.mark_download_failed(item.id, "timeout").unwrap();
        let retried = shell.retry_failed_download(item.id).unwrap();
        assert_eq!(retried.state, DownloadState::Queued);
        assert!(retried.error.is_none());
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
    }

    #[test]
    fn s39_clear_all_downloads_persist_v29() {
        let mut shell = ShellState::new();
        let tab_id = shell.active_tab_id;
        shell.queue_download("https://a", "a.bin", tab_id);
        shell.queue_download("https://b", "b.bin", tab_id);
        assert_eq!(shell.clear_all_downloads(), 2);
        assert!(shell.download_shelf_status().items.is_empty());
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(snap.downloads.is_empty());
    }

    #[test]
    fn s40_shell_settings_keyboard_shortcut_persist_v30() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.shell_settings_keyboard_shortcut = false;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(!snap.shell_settings.shell_settings_keyboard_shortcut);
    }

    #[test]
    fn s41_download_failed_enter_retries_persist_v31() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.download_failed_enter_retries = false;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(!snap.shell_settings.download_failed_enter_retries);
    }

    #[test]
    fn s50_tab_shift_chord_keyboard_shortcut_persist_v39() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.tab_shift_chord_keyboard_shortcut = false;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(!snap.shell_settings.tab_shift_chord_keyboard_shortcut);
    }

    #[test]
    fn s52_chrome_p6_keyboard_tour_extend() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P6 S52"));
        assert!(spec.contains("Control+j"));
        assert!(spec.contains("shell_download_active_tab"));
        assert!(root.join("docs/SHELL_CHROME_P6.md").is_file());
    }

    #[test]
    fn s207_chrome_p50_program_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P50_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p50-merge.mjs")
            .is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-program-complete.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P50_MERGE.md")).expect("p50 merge");
        assert!(merge.contains("cursor/shell-chrome-p50-merge-7ba5"));
        assert!(merge.contains("cursor/shell-chrome-p50-s207-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s206_chrome_p50_shell_waves_program_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P50 S206"));
        assert!(spec.contains("chrome_shell_waves_program_ok"));
    }

    #[test]
    fn s205_chrome_p50_program_wave_complete() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("CHROME_SHELL_WAVES_PROGRAM_WAVE_ID"));
        assert!(chrome.contains("programOk"));
        assert!(root.join("docs/SHELL_CHROME_P50.md").is_file());
    }

    #[test]
    fn s204_chrome_p49_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P49_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p49-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P49_MERGE.md")).expect("p49 merge");
        assert!(merge.contains("cursor/shell-chrome-p49-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s203_chrome_p49_program_wave_panel_open() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P49 S203"));
        assert!(spec.contains("programOk"));
    }

    #[test]
    fn s202_chrome_p49_program_wave_panel_snapshot() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("programWaveId"));
        assert!(root.join("docs/SHELL_CHROME_P49.md").is_file());
    }

    #[test]
    fn s201_chrome_p48_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P48_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p48-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P48_MERGE.md")).expect("p48 merge");
        assert!(merge.contains("cursor/shell-chrome-p48-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s200_chrome_p48_program_wave_dataset_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P48 S200"));
        assert!(spec.contains("data-chrome-shell-waves-program-wave"));
    }

    #[test]
    fn s199_chrome_p48_program_wave_manifest_html() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("chromeShellWavesProgramWave"));
        assert!(chrome.contains("programWaveId"));
        assert!(root.join("docs/SHELL_CHROME_P48.md").is_file());
    }

    #[test]
    fn s198_chrome_p47_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P47_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p47-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P47_MERGE.md")).expect("p47 merge");
        assert!(merge.contains("cursor/shell-chrome-p47-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s197_chrome_p47_parity_wave_dataset_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P47 S197"));
        assert!(spec.contains("data-chrome-shell-waves-parity-wave"));
    }

    #[test]
    fn s196_chrome_p47_parity_wave_manifest_html() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("chromeShellWavesParityWave"));
        assert!(chrome.contains("parityWaveId"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P47 S197"));
        assert!(root.join("docs/SHELL_CHROME_P47.md").is_file());
    }

    #[test]
    fn s195_chrome_p46_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P46_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p46-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P46_MERGE.md")).expect("p46 merge");
        assert!(merge.contains("cursor/shell-chrome-p46-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s194_chrome_p46_shell_waves_parity_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P46 S194"));
        assert!(spec.contains("parityOk"));
        assert!(spec.contains("chrome_shell_waves_parity_ok"));
    }

    #[test]
    fn s193_chrome_p46_shell_waves_parity() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("CHROME_SHELL_WAVES_PARITY_WAVE_ID"));
        assert!(chrome.contains("chromeShellWavesManifestHtmlParity"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P46 S193"));
        assert!(root.join("docs/SHELL_CHROME_P46.md").is_file());
    }

    #[test]
    fn s192_chrome_p45_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P45_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p45-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P45_MERGE.md")).expect("p45 merge");
        assert!(merge.contains("cursor/shell-chrome-p45-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s191_chrome_p45_snapshot_wave_dataset_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P45 S191"));
        assert!(spec.contains("data-chrome-shell-waves-snapshot-wave"));
    }

    #[test]
    fn s190_chrome_p45_snapshot_wave_manifest_html() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("chromeShellWavesSnapshotWave"));
        assert!(chrome.contains("snapshotWaveId"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P45 S191"));
        assert!(root.join("docs/SHELL_CHROME_P45.md").is_file());
    }

    #[test]
    fn s189_chrome_p44_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P44_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p44-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P44_MERGE.md")).expect("p44 merge");
        assert!(merge.contains("cursor/shell-chrome-p44-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s188_chrome_p44_shell_waves_snapshot_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P44 S188"));
        assert!(spec.contains("__chromeShellWavesSnapshot"));
    }

    #[test]
    fn s187_chrome_p44_shell_waves_snapshot() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("CHROME_SHELL_WAVES_SNAPSHOT_WAVE_ID"));
        assert!(chrome.contains("publishChromeShellWavesSnapshotForTour"));
        assert!(chrome.contains("publish_chrome_shell_waves_snapshot"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P44 S187"));
        assert!(root.join("docs/SHELL_CHROME_P44.md").is_file());
    }

    #[test]
    fn s186_chrome_p43_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P43_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p43-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P43_MERGE.md")).expect("p43 merge");
        assert!(merge.contains("cursor/shell-chrome-p43-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s185_chrome_p43_shell_waves_manifest_id_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P43 S185"));
        assert!(spec.contains("data-chrome-shell-waves-manifest"));
    }

    #[test]
    fn s184_chrome_p43_shell_waves_manifest_id() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("CHROME_SHELL_WAVES_MANIFEST_ID"));
        assert!(chrome.contains("chromeShellWavesManifest"));
        assert!(chrome.contains("manifestId"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P43 S185"));
        assert!(root.join("docs/SHELL_CHROME_P43.md").is_file());
    }

    #[test]
    fn s183_chrome_p42_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P42_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p42-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P42_MERGE.md")).expect("p42 merge");
        assert!(merge.contains("cursor/shell-chrome-p42-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s182_chrome_p42_wave_markers_sync_dataset() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P42 S182"));
        assert!(spec.contains("data-chrome-side-panel-wave-markers-sync"));
    }

    #[test]
    fn s181_chrome_p42_wave_markers_sync_html() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("chromeSidePanelWaveMarkersSync"));
        assert!(chrome.contains("CHROME_SIDE_PANEL_WAVE_MARKERS_SYNC"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P42 S182"));
        assert!(root.join("docs/SHELL_CHROME_P42.md").is_file());
    }

    #[test]
    fn s180_chrome_p41_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P41_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p41-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P41_MERGE.md")).expect("p41 merge");
        assert!(merge.contains("cursor/shell-chrome-p41-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s179_chrome_p41_shell_waves_tour_dataset() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P41 S179"));
        assert!(spec.contains("data-chrome-shell-waves-tour-wave"));
        assert!(spec.contains("shell-waves-tour-v1"));
    }

    #[test]
    fn s178_chrome_p41_shell_waves_tour_wave_id() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("CHROME_SHELL_WAVES_TOUR_WAVE_ID"));
        assert!(chrome.contains("chromeShellWavesTourWave"));
        assert!(chrome.contains("tourWaveId"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P41 S179"));
        assert!(root.join("docs/SHELL_CHROME_P41.md").is_file());
    }

    #[test]
    fn s177_chrome_p40_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P40_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p40-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P40_MERGE.md")).expect("p40 merge");
        assert!(merge.contains("cursor/shell-chrome-p40-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s176_chrome_p40_shell_waves_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P40 S176"));
        assert!(spec.contains("__chromeShellWaves"));
    }

    #[test]
    fn s175_chrome_p40_shell_waves_manifest() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("CHROME_SHELL_WAVES_MANIFEST"));
        assert!(chrome.contains("publishChromeShellWavesForTour"));
        assert!(chrome.contains("publish_chrome_shell_waves"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P40 S175"));
        assert!(root.join("docs/SHELL_CHROME_P40.md").is_file());
    }

    #[test]
    fn s174_chrome_p39_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P39_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p39-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P39_MERGE.md")).expect("p39 merge");
        assert!(merge.contains("cursor/shell-chrome-p39-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s173_chrome_p39_wave_markers_open_panel() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P39 S173"));
        assert!(spec.contains("sync_side_panel_wave_markers"));
    }

    #[test]
    fn s172_chrome_p39_wave_markers_a11y_sync() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("CHROME_SIDE_PANEL_WAVE_MARKERS_SYNC"));
        assert!(chrome.contains("sync_side_panel_wave_markers"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P39 S172"));
        assert!(root.join("docs/SHELL_CHROME_P39.md").is_file());
    }

    #[test]
    fn s171_chrome_p38_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P38_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p38-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P38_MERGE.md")).expect("p38 merge");
        assert!(merge.contains("cursor/shell-chrome-p38-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s170_chrome_p38_wave_markers_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P38 S170"));
        assert!(spec.contains("data-chrome-side-panel-inert-wave"));
        assert!(spec.contains("option-a-p19-p30"));
    }

    #[test]
    fn s169_chrome_p38_side_panel_wave_markers() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("syncChromeSidePanelWaveMarkers"));
        assert!(chrome.contains("sync_side_panel_wave_markers"));
        assert!(chrome.contains("chromeSidePanelInertWave"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P39 S172") || spec.contains("P38 S169"));
        assert!(root.join("docs/SHELL_CHROME_P38.md").is_file());
    }

    #[test]
    fn s168_chrome_p37_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P37_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p37-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P37_MERGE.md")).expect("p37 merge");
        assert!(merge.contains("cursor/shell-chrome-p37-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s167_chrome_p37_close_keyshortcuts_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P37 S167"));
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("history-panel-close"));
        assert!(html.contains("aria-keyshortcuts=\"Escape\""));
    }

    #[test]
    fn s166_chrome_p37_side_panel_close_keyshortcuts() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("CHROME_SIDE_PANEL_CLOSE_KEYSHORTCUT"));
        assert!(chrome.contains("syncChromeSidePanelCloseKeyShortcuts"));
        assert!(chrome.contains("sync_side_panel_close_keyshortcuts"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P37 S166"));
        assert!(root.join("docs/SHELL_CHROME_P37.md").is_file());
    }

    #[test]
    fn s165_chrome_p36_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P36_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p36-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P36_MERGE.md")).expect("p36 merge");
        assert!(merge.contains("cursor/shell-chrome-p36-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s164_chrome_p36_a11y_wave_verify_script() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root
            .join("scripts/verify-shell-chrome-p36-a11y-wave.mjs")
            .is_file());
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P36 S164"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P36.md")).expect("doc");
        assert!(doc.contains("**S164**"));
    }

    #[test]
    fn s163_chrome_p36_side_panel_a11y_wave_manifest() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("CHROME_SIDE_PANEL_A11Y_WAVE_ID"));
        assert!(chrome.contains("side-panel-a11y-p32-p35"));
        assert!(chrome.contains("CHROME_SIDE_PANEL_TOGGLE_KEYSHORTCUTS"));
        assert!(root.join("docs/SHELL_CHROME_P36.md").is_file());
    }

    #[test]
    fn s162_chrome_p35_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P35_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p35-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P35_MERGE.md")).expect("p35 merge");
        assert!(merge.contains("cursor/shell-chrome-p35-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s161_chrome_p35_keyshortcuts_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P35 S161"));
        assert!(spec.contains("aria-keyshortcuts"));
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("aria-keyshortcuts=\"Control+H\""));
    }

    #[test]
    fn s160_chrome_p35_side_panel_toggle_keyshortcuts() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("CHROME_SIDE_PANEL_TOGGLE_KEYSHORTCUTS"));
        assert!(chrome.contains("syncChromeSidePanelToggleKeyShortcuts"));
        assert!(chrome.contains("sync_side_panel_keyshortcuts"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P35 S160"));
        assert!(root.join("docs/SHELL_CHROME_P35.md").is_file());
    }

    #[test]
    fn s159_chrome_p34_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P34_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p34-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P34_MERGE.md")).expect("p34 merge");
        assert!(merge.contains("cursor/shell-chrome-p34-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s158_chrome_p34_haspopup_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P34 S158"));
        assert!(spec.contains("aria-haspopup"));
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("aria-haspopup=\"dialog\""));
    }

    #[test]
    fn s157_chrome_p34_side_panel_toggle_haspopup() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("CHROME_SIDE_PANEL_TOGGLE_HASPOPUP"));
        assert!(chrome.contains("syncChromeSidePanelToggleHasPopup"));
        assert!(chrome.contains("sync_side_panel_haspopup"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P34 S157"));
        assert!(root.join("docs/SHELL_CHROME_P34.md").is_file());
    }

    #[test]
    fn s156_chrome_p33_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P33_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p33-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P33_MERGE.md")).expect("p33 merge");
        assert!(merge.contains("cursor/shell-chrome-p33-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s155_chrome_p33_announcer_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P33 S155"));
        assert!(spec.contains("chrome-side-panel-announcer"));
        let tr =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/locales/tr.ftl")).expect("tr");
        assert!(tr.contains("chrome-side-panel-opened"));
        assert!(tr.contains("chrome-side-panel-closed"));
    }

    #[test]
    fn s154_chrome_p33_side_panel_announcer() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("CHROME_SIDE_PANEL_ANNOUNCER_ID"));
        assert!(chrome.contains("syncChromeSidePanelAnnouncer"));
        assert!(chrome.contains("sync_side_panel_announcer"));
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("chrome-side-panel-announcer"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P33 S154"));
        assert!(root.join("docs/SHELL_CHROME_P33.md").is_file());
    }

    #[test]
    fn s153_chrome_p32_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P32_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p32-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P32_MERGE.md")).expect("p32 merge");
        assert!(merge.contains("cursor/shell-chrome-p32-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s152_chrome_p32_a11y_theme_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P32 S152"));
        assert!(spec.contains("data-chrome-a11y-theme"));
        let css =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/styles.css")).expect("css");
        assert!(css.contains("side-panel-focus-v1"));
    }

    #[test]
    fn s151_chrome_p32_side_panel_a11y_theme() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("CHROME_A11Y_THEME_SIDE_PANEL"));
        assert!(chrome.contains("syncChromeSidePanelA11yTheme"));
        assert!(chrome.contains("sync_side_panel_a11y_theme"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P32 S151"));
        assert!(root.join("docs/SHELL_CHROME_P32.md").is_file());
    }

    #[test]
    fn s150_chrome_p31_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P31_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p31-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P31_MERGE.md")).expect("p31 merge");
        assert!(merge.contains("cursor/shell-chrome-p31-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s149_chrome_p31_option_a_verify_script() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root
            .join("scripts/verify-shell-chrome-p31-option-a.mjs")
            .is_file());
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P31 S149"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P31.md")).expect("doc");
        assert!(doc.contains("**S149**"));
    }

    #[test]
    fn s148_chrome_p31_option_a_inert_wave_manifest() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("CHROME_SIDE_PANEL_INERT_WAVE_ID"));
        assert!(chrome.contains("option-a-p19-p30"));
        assert!(chrome.contains("#chrome-panels"));
        assert!(root.join("docs/SHELL_CHROME_P31.md").is_file());
    }

    #[test]
    fn s147_chrome_p30_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P30_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p30-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P30_MERGE.md")).expect("p30 merge");
        assert!(merge.contains("cursor/shell-chrome-p30-s146-7ba5"));
        assert!(merge.contains("cursor/shell-chrome-p30-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s146_chrome_p30_inert_hidden_panels_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P30 S146"));
        assert!(spec.contains("site-permissions-panel"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P30.md")).expect("doc");
        assert!(doc.contains("**S146**"));
    }

    #[test]
    fn s145_chrome_p30_inert_hidden_side_panels() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("syncChromeSidePanelInert"));
        assert!(chrome.contains("CHROME_SIDE_PANEL_TOGGLE"));
        let body = chrome
            .split("export function syncChromeSidePanelInert")
            .nth(1)
            .unwrap_or("");
        assert!(body.contains("isOpen"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P30 S145"));
        assert!(root.join("docs/SHELL_CHROME_P30.md").is_file());
    }

    #[test]
    fn s144_chrome_p29_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P29_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p29-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P29_MERGE.md")).expect("p29 merge");
        assert!(merge.contains("cursor/shell-chrome-p29-s143-7ba5"));
        assert!(merge.contains("cursor/shell-chrome-p29-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s143_chrome_p29_inert_chrome_panels_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P29 S143"));
        assert!(spec.contains("#chrome-panels"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P29.md")).expect("doc");
        assert!(doc.contains("**S143**"));
    }

    #[test]
    fn s142_chrome_p29_inert_chrome_panels() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("#chrome-panels"));
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("id=\"chrome-panels\""));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P29 S142"));
        assert!(root.join("docs/SHELL_CHROME_P29.md").is_file());
    }

    #[test]
    fn s141_chrome_p28_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P28_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p28-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P28_MERGE.md")).expect("p28 merge");
        assert!(merge.contains("cursor/shell-chrome-p28-s140-7ba5"));
        assert!(merge.contains("cursor/shell-chrome-p28-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s140_chrome_p28_inert_nav_form_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P28 S140"));
        assert!(spec.contains("#nav-form-chrome"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P28.md")).expect("doc");
        assert!(doc.contains("**S140**"));
    }

    #[test]
    fn s139_chrome_p28_inert_nav_form() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("#nav-form-chrome"));
        assert!(chrome.contains("#nav-form-actions"));
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("id=\"nav-form-chrome\""));
        assert!(html.contains("id=\"history-panel-toggle\""));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P28 S139"));
        assert!(root.join("docs/SHELL_CHROME_P28.md").is_file());
    }

    #[test]
    fn s138_chrome_p27_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P27_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p27-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P27_MERGE.md")).expect("p27 merge");
        assert!(merge.contains("cursor/shell-chrome-p27-s137-7ba5"));
        assert!(merge.contains("cursor/shell-chrome-p27-merge-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s137_chrome_p27_inert_omnibox_tab_strip_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P27 S137"));
        assert!(spec.contains("site-permissions-panel"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P27.md")).expect("doc");
        assert!(doc.contains("**S137**"));
    }

    #[test]
    fn s136_chrome_p27_inert_omnibox_tab_strip() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains(".tab-strip"));
        assert!(chrome.contains("#omnibox"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P27 S136"));
        assert!(root.join("docs/SHELL_CHROME_P27.md").is_file());
    }

    #[test]
    fn s135_chrome_p26_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P26_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p26-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P26_MERGE.md")).expect("p26 merge");
        assert!(merge.contains("#733"));
        assert!(merge.contains("cursor/shell-chrome-p26-s134-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s134_chrome_p26_inert_download_shelf_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P26 S134"));
        assert!(spec.contains("#download-shelf"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P26.md")).expect("doc");
        assert!(doc.contains("**S134**"));
    }

    #[test]
    fn s133_chrome_p26_inert_download_shelf() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("#download-shelf"));
        assert!(chrome.contains("#download-shelf-toolbar"));
        assert!(chrome.contains("CHROME_SIDE_PANEL_INERT_TARGETS"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P26 S133"));
        assert!(root.join("docs/SHELL_CHROME_P26.md").is_file());
    }

    #[test]
    fn s132_chrome_p25_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P25_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p25-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P25_MERGE.md")).expect("p25 merge");
        assert!(merge.contains("#726"));
        assert!(merge.contains("cursor/shell-chrome-p25-s131-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s131_chrome_p25_inert_bookmark_bar_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P25 S131"));
        assert!(spec.contains("#bookmark-bar"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P25.md")).expect("doc");
        assert!(doc.contains("**S131**"));
    }

    #[test]
    fn s130_chrome_p25_inert_bookmark_bar() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("#bookmark-bar"));
        assert!(chrome.contains("CHROME_SIDE_PANEL_INERT_TARGETS"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P25 S130"));
        assert!(root.join("docs/SHELL_CHROME_P25.md").is_file());
    }

    #[test]
    fn s128_chrome_p24_inert_find_bar_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P24 S128"));
        assert!(spec.contains("#find-bar"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P24.md")).expect("doc");
        assert!(doc.contains("**S128**"));
    }

    #[test]
    fn s127_chrome_p24_inert_find_bar() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("#find-bar"));
        assert!(chrome.contains("CHROME_SIDE_PANEL_INERT_TARGETS"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P24 S127"));
        assert!(root.join("docs/SHELL_CHROME_P24.md").is_file());
    }

    #[test]
    fn s126_chrome_p23_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P23_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p23-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P23_MERGE.md")).expect("p23 merge");
        assert!(merge.contains("#718"));
        assert!(merge.contains("cursor/shell-chrome-p23-s125-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s125_chrome_p23_side_panel_open_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P23 S125"));
        assert!(spec.contains("site-permissions-panel"));
        assert!(spec.contains("shell-settings-panel"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P23.md")).expect("doc");
        assert!(doc.contains("**S125**"));
    }

    #[test]
    fn s124_chrome_p23_side_panel_open_flag() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("syncChromeSidePanelOpenFlag"));
        assert!(chrome.contains("chromeSidePanelOpen"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P23 S124"));
        assert!(root.join("docs/SHELL_CHROME_P23.md").is_file());
    }

    #[test]
    fn s123_chrome_p22_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P22_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p22-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P22_MERGE.md")).expect("p22 merge");
        assert!(merge.contains("#714"));
        assert!(merge.contains("cursor/shell-chrome-p22-s122-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s122_chrome_p22_inert_status_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P22 S122"));
        assert!(spec.contains("#render-status"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P22.md")).expect("doc");
        assert!(doc.contains("**S122**"));
    }

    #[test]
    fn s121_chrome_p22_inert_status_regions() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("#nav-error"));
        assert!(chrome.contains("#render-status"));
        assert!(chrome.contains("CHROME_SIDE_PANEL_INERT_TARGETS"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P22 S121"));
        assert!(root.join("docs/SHELL_CHROME_P22.md").is_file());
    }

    #[test]
    fn s120_chrome_p21_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P21_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p21-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P21_MERGE.md")).expect("p21 merge");
        assert!(merge.contains("#709"));
        assert!(merge.contains("cursor/shell-chrome-p21-s119-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s119_chrome_p21_site_perms_shift_trap() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P21 S119"));
        assert!(spec.contains("Shift+Tab"));
        assert!(spec.contains("shell_site_permissions_panel"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P21.md")).expect("doc");
        assert!(doc.contains("**S119**"));
    }

    #[test]
    fn s118_chrome_p21_tab_trap_site_perms() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        let chrome_trap = chrome
            .split("handleChromeSidePanelTabTrap")
            .nth(1)
            .unwrap_or("");
        assert!(chrome_trap.contains("aria-modal"));
        assert!(chrome_trap.contains("dialog"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P21 S118"));
        assert!(spec.contains("site-permissions-rows"));
        assert!(root.join("docs/SHELL_CHROME_P21.md").is_file());
    }

    #[test]
    fn s117_chrome_p20_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P20_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p20-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P20_MERGE.md")).expect("p20 merge");
        assert!(merge.contains("#705"));
        assert!(merge.contains("cursor/shell-chrome-p20-s116-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s116_chrome_p20_tab_trap_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P20 S116"));
        assert!(spec.contains("Shift+Tab"));
        assert!(spec.contains("shell-settings-panel"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P20.md")).expect("doc");
        assert!(doc.contains("**S116**"));
    }

    #[test]
    fn s115_chrome_p20_side_panel_tab_trap() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("handleChromeSidePanelTabTrap"));
        assert!(chrome.contains("side_panel_tab_trap"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P20 S115"));
        assert!(root.join("docs/SHELL_CHROME_P20.md").is_file());
    }

    #[test]
    fn s114_chrome_p19_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P19_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p19-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P19_MERGE.md")).expect("p19 merge");
        assert!(merge.contains("#701"));
        assert!(merge.contains("cursor/shell-chrome-p19-s113-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s113_chrome_p19_inert_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P19 S113"));
        assert!(spec.contains("#integration-panel"));
        assert!(spec.contains("main.viewport"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P19.md")).expect("doc");
        assert!(doc.contains("**S113**"));
    }

    #[test]
    fn s112_chrome_p19_side_panel_inert() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("syncChromeSidePanelInert"));
        assert!(chrome.contains("CHROME_SIDE_PANEL_INERT_TARGETS"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P19 S112"));
        assert!(root.join("docs/SHELL_CHROME_P19.md").is_file());
    }

    #[test]
    fn s111_chrome_p18_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P18_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p18-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P18_MERGE.md")).expect("p18 merge");
        assert!(merge.contains("#697"));
        assert!(merge.contains("cursor/shell-chrome-p18-s110-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s110_chrome_p18_describedby_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P18 S110"));
        assert!(spec.contains("site-permissions-panel-desc"));
        assert!(spec.contains("shell-settings-panel-desc"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P18.md")).expect("doc");
        assert!(doc.contains("**S110**"));
    }

    #[test]
    fn s109_chrome_p18_side_panel_describedby() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("syncChromeSidePanelDescribedBy"));
        assert!(chrome.contains("CHROME_SIDE_PANEL_DESC"));
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("history-panel-desc"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P18 S109"));
        assert!(root.join("docs/SHELL_CHROME_P18.md").is_file());
    }

    #[test]
    fn s108_chrome_p17_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P17_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p17-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P17_MERGE.md")).expect("p17 merge");
        assert!(merge.contains("#693"));
        assert!(merge.contains("cursor/shell-chrome-p17-s107-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s107_chrome_p17_labelledby_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P17 S107"));
        assert!(spec.contains("site-permissions-panel-title"));
        assert!(spec.contains("shell-settings-panel-title"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P17.md")).expect("doc");
        assert!(doc.contains("**S107**"));
    }

    #[test]
    fn s106_chrome_p17_side_panel_labelledby() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("syncChromeSidePanelLabelledBy"));
        assert!(chrome.contains("CHROME_SIDE_PANEL_TITLE"));
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("history-panel-title"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P17 S106"));
        assert!(root.join("docs/SHELL_CHROME_P17.md").is_file());
    }

    #[test]
    fn s105_chrome_p16_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P16_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p16-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P16_MERGE.md")).expect("p16 merge");
        assert!(merge.contains("#689"));
        assert!(merge.contains("cursor/shell-chrome-p16-s104-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s104_chrome_p16_dialog_role_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P16 S104"));
        assert!(spec.contains("#shell-settings-panel"));
        assert!(spec.contains("#site-permissions-panel"));
        assert!(root.join("docs/SHELL_CHROME_P16.md").is_file());
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P16.md")).expect("doc");
        assert!(doc.contains("**S104**"));
    }

    #[test]
    fn s103_chrome_p16_side_panel_dialog_role() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("syncChromeSidePanelDialogRole"));
        assert!(chrome.contains("aria-modal"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P16 S103"));
        assert!(root.join("docs/SHELL_CHROME_P16.md").is_file());
    }

    #[test]
    fn s102_chrome_p15_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P15_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p15-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P15_MERGE.md")).expect("p15 merge");
        assert!(merge.contains("#685"));
        assert!(merge.contains("cursor/shell-chrome-p15-s101-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s101_chrome_p15_startup_aria_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P15 S101"));
        assert!(spec.contains("#site-permissions-toggle"));
        assert!(spec.contains("#shell-settings-toggle"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P15.md")).expect("p15");
        assert!(doc.contains("**S101**"));
    }

    #[test]
    fn s100_chrome_p15_side_panel_a11y_init() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("initChromeSidePanelA11y"));
        assert!(chrome.contains("initChromeSidePanelA11y();"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P15 S100"));
        assert!(spec.contains("init_side_panel_a11y"));
        assert!(root.join("docs/SHELL_CHROME_P15.md").is_file());
    }

    #[test]
    fn s99_chrome_p14_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P14_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p14-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P14_MERGE.md")).expect("p14 merge");
        assert!(merge.contains("#681"));
        assert!(merge.contains("cursor/shell-chrome-p14-s98-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s98_chrome_p14_a11y_sync_tour_extend() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P14 S98"));
        assert!(spec.contains("sync_side_panel_a11y"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P14.md")).expect("p14");
        assert!(doc.contains("**S98**"));
    }

    #[test]
    fn s97_chrome_p14_side_panel_a11y_sync() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("syncChromeSidePanelA11y"));
        assert!(chrome.contains("syncChromeSidePanelToggleExpanded"));
        assert!(chrome.contains("syncChromeSidePanelA11y(id)"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P14 S97"));
        assert!(spec.contains("sync_side_panel_a11y"));
        assert!(root.join("docs/SHELL_CHROME_P14.md").is_file());
    }

    #[test]
    fn s96_chrome_p13_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P13_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p13-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P13_MERGE.md")).expect("p13 merge");
        assert!(merge.contains("#677"));
        assert!(merge.contains("cursor/shell-chrome-p13-s95-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s95_chrome_p13_settings_aria_hidden_tour() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P13 S95"));
        assert!(spec.contains("#shell-settings-panel"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P13.md")).expect("p13");
        assert!(doc.contains("**S95**"));
    }

    #[test]
    fn s94_chrome_p13_side_panel_aria_hidden() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("syncChromeSidePanelAriaHidden"));
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("history-panel"));
        assert!(html.contains("aria-hidden=\"true\""));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P13 S94"));
        assert!(root.join("docs/SHELL_CHROME_P13.md").is_file());
    }

    #[test]
    fn s93_chrome_p12_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P12_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p12-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P12_MERGE.md")).expect("p12 merge");
        assert!(merge.contains("#673"));
        assert!(merge.contains("cursor/shell-chrome-p12-s92-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s92_chrome_p12_side_panel_aria_tour_extend() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains(r#"aria-controls="site-permissions-panel""#));
        assert!(html.contains(r#"aria-controls="shell-settings-panel""#));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P12 S92"));
        assert!(spec.contains("#site-permissions-toggle"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P12.md")).expect("p12");
        assert!(doc.contains("**S92**"));
    }

    #[test]
    fn s91_chrome_p12_side_panel_aria_expanded() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("syncChromeSidePanelToggleExpanded"));
        assert!(chrome.contains("aria-expanded"));
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains(r#"aria-controls="history-panel""#));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P12 S91"));
        assert!(root.join("docs/SHELL_CHROME_P12.md").is_file());
    }

    #[test]
    fn s90_chrome_p11_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P11_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p11-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P11_MERGE.md")).expect("p11 merge");
        assert!(merge.contains("#669"));
        assert!(merge.contains("cursor/shell-chrome-p11-s89-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s89_chrome_p11_side_panel_focus_tour_extend() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("site-permissions-toggle"));
        assert!(chrome.contains("shell-settings-toggle"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P11 S89"));
        assert!(spec.contains("#site-permissions-panel-close"));
        assert!(spec.contains("#shell-settings-toggle"));
    }

    #[test]
    fn s88_chrome_p11_side_panel_close_focus_toggle() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("focusChromeSidePanelToggle"));
        assert!(chrome.contains("CHROME_SIDE_PANEL_TOGGLE"));
        assert!(chrome.contains("history-panel-toggle"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P11 S88"));
        let doc = fs::read_to_string(root.join("docs/SHELL_CHROME_P11.md")).expect("p11");
        assert!(doc.contains("**S88**"));
    }

    #[test]
    fn s87_chrome_p11_side_panel_open_focus_close() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("focusChromeSidePanelClose"));
        assert!(chrome.contains("chrome-side-panel-close"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P11 S87"));
        assert!(root.join("docs/SHELL_CHROME_P11.md").is_file());
    }

    #[test]
    fn s86_chrome_p10_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P10_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p10-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P10_MERGE.md")).expect("p10 merge");
        assert!(merge.contains("#664"));
        assert!(merge.contains("cursor/shell-chrome-p10-s85-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s85_chrome_p10_settings_ctrl_enter_save() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("__lertivaShellSaveSettings"));
        assert!(chrome.contains("shell-settings-panel"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P10 S85"));
    }

    #[test]
    fn s84_chrome_p10_side_panel_close_buttons() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        for id in [
            "history-panel-close",
            "site-permissions-panel-close",
            "shell-settings-panel-close",
        ] {
            assert!(html.contains(id), "missing {id}");
        }
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("panelId}-close"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P10 S84"));
    }

    #[test]
    fn s83_chrome_p10_side_panel_escape_dismiss() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("dismissOpenChromeSidePanel"));
        assert!(chrome.contains("chrome-side-panel:not(.hidden)"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P10 S83"));
    }

    #[test]
    fn s82_chrome_p10_settings_escape_dismiss() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let chrome = fs::read_to_string(root.join("apps/explorer-desktop/ui/shell-chrome.js"))
            .expect("chrome");
        assert!(chrome.contains("dismissOpenChromeSidePanel"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P10 S82"));
        assert!(root.join("docs/SHELL_CHROME_P10.md").is_file());
    }

    #[test]
    fn s81_chrome_p9_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P9_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p9-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P9_MERGE.md")).expect("p9 merge");
        assert!(merge.contains("#658"));
        assert!(merge.contains("cursor/shell-chrome-p9-s80-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s80_chrome_p9_settings_save_status() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("shell-settings-save-status"));
        assert!(html.contains("aria-live=\"polite\""));
        let main_js =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/main.js")).expect("main");
        assert!(main_js.contains("shell-settings-saved-status"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P9 S80"));
    }

    #[test]
    fn s79_chrome_p9_settings_sticky_save() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        let profile = html.find("shell-settings-profile-group").expect("profile");
        let profile_end = html[profile..].find("</fieldset>").expect("fe") + profile;
        let body_close = html[profile_end..].find("</div>").expect("close") + profile_end;
        let actions = html.find("shell-settings-actions-group").expect("actions");
        assert!(actions > body_close);
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P9 S79"));
    }

    #[test]
    fn s78_chrome_p9_settings_section_order() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        let order = [
            "shell-settings-appearance-group",
            "shell-settings-shortcuts-group",
            "shell-settings-downloads-group",
            "shell-settings-profile-group",
            "shell-settings-actions-group",
        ];
        let mut last = 0usize;
        for id in order {
            let needle = format!(r#"id="{id}""#);
            let pos = html
                .find(&needle)
                .unwrap_or_else(|| panic!("missing {needle}"));
            assert!(pos > last, "section order: {id}");
            last = pos;
        }
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P9 S78"));
    }

    #[test]
    fn s77_chrome_p9_settings_scroll_body() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("shell-settings-body"));
        assert!(html.contains("shell-settings-panel"));
        let body_start = html.find("shell-settings-body").expect("body");
        let (_profile, profile_end) =
            settings_fieldset_bounds(&html, "shell-settings-profile-group");
        let body_close = html[profile_end..].find("</div>").expect("close") + profile_end;
        let (actions, _) = settings_fieldset_bounds(&html, "shell-settings-actions-group");
        assert!(actions > body_close);
        let (appearance, appearance_end) =
            settings_fieldset_bounds(&html, "shell-settings-appearance-group");
        assert!(appearance > body_start && appearance_end < body_close);
        let css =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/styles.css")).expect("css");
        assert!(css.contains("overflow-y: auto"));
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P9 S77"));
    }

    #[test]
    fn s76_chrome_p9_settings_actions_group() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("shell-settings-actions-group"));
        let (group_start, group_end) =
            settings_fieldset_bounds(&html, "shell-settings-actions-group");
        let save_pos = html.find(r#"id="shell-settings-save""#).expect("save");
        assert!(save_pos > group_start && save_pos < group_end);
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P9 S76"));
        assert!(root.join("docs/SHELL_CHROME_P9.md").is_file());
    }

    #[test]
    fn s75_chrome_p8_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P8_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p8-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P8_MERGE.md")).expect("p8 merge");
        assert!(merge.contains("#651"));
        assert!(merge.contains("cursor/shell-chrome-p8-s74-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s74_chrome_p8_settings_appearance_group() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("shell-settings-appearance-group"));
        let (group_start, group_end) =
            settings_fieldset_bounds(&html, "shell-settings-appearance-group");
        for needle in [
            "settings-homepage",
            "settings-search-engine",
            "settings-default-zoom",
            "settings-bookmark-bar",
        ] {
            let pos = html.find(needle).expect(needle);
            assert!(
                pos > group_start && pos < group_end,
                "{needle} must live in shell-settings-appearance-group (P8 S74)"
            );
        }
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P8 S74"));
    }

    #[test]
    fn s73_chrome_p8_settings_profile_group() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("shell-settings-profile-group"));
        let (group_start, group_end) =
            settings_fieldset_bounds(&html, "shell-settings-profile-group");
        let profile_pos = html.find(r#"id="settings-profile""#).expect("profile");
        assert!(profile_pos > group_start && profile_pos < group_end);
        let startup_pos = html.find(r#"id="settings-startup-mode""#).expect("startup");
        assert!(
            startup_pos > group_start && startup_pos < group_end,
            "startup control lives in shell-settings-profile-group (P8 S73)"
        );
        let switch_pos = html
            .find(r#"id="shell-profile-switch""#)
            .expect("shell-profile-switch");
        assert!(switch_pos > group_start && switch_pos < group_end);
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P8 S73"));
    }

    #[test]
    fn s72_chrome_p8_settings_downloads_group() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("shell-settings-downloads-group"));
        let (group_start, group_end) =
            settings_fieldset_bounds(&html, "shell-settings-downloads-group");
        for needle in [
            "settings-download-dir",
            "settings-download-failed-enter-retries",
        ] {
            let pos = html.find(needle).expect(needle);
            assert!(pos > group_start && pos < group_end);
        }
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P8 S72"));
    }

    #[test]
    fn s71_chrome_p8_home_shortcut_in_group() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        let (group_start, group_end) =
            settings_fieldset_bounds(&html, "shell-settings-shortcuts-group");
        let home_pos = html.find("settings-home-keyboard-shortcut").expect("home");
        assert!(home_pos > group_start && home_pos < group_end);
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P8 S71"));
    }

    #[test]
    fn s70_chrome_p8_settings_shortcuts_group() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let html =
            fs::read_to_string(root.join("apps/explorer-desktop/ui/index.html")).expect("html");
        assert!(html.contains("shell-settings-shortcuts-group"));
        assert!(root.join("docs/SHELL_CHROME_P8.md").is_file());
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P8 S70"));
    }

    #[test]
    fn s69_chrome_p7_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P7_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p7-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P7_MERGE.md")).expect("p7 merge");
        assert!(merge.contains("#644"));
        assert!(merge.contains("cursor/shell-chrome-p7-s68-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s68_chrome_p7_keyboard_tour_tab_chords() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P7 S68"));
        assert!(spec.contains("shell_toggle_pin_tab"));
        assert!(spec.contains("tab_shift_chord_keyboard_shortcut is off"));
    }

    #[test]
    fn s67_chrome_p7_keyboard_tour_history_back() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P7 S67"));
        assert!(spec.contains("shell_go_back"));
        assert!(spec.contains("history_navigation_keyboard_shortcut is off for back"));
    }

    #[test]
    fn s66_chrome_p7_keyboard_tour_refresh() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P7 S66"));
        assert!(spec.contains("refresh_tab"));
        assert!(spec.contains("refresh_keyboard_shortcut is off"));
    }

    #[test]
    fn s65_chrome_p7_keyboard_tour_find_in_page() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P7 S65"));
        assert!(spec.contains("find-bar"));
        assert!(spec.contains("find_in_page_keyboard_shortcut is off"));
    }

    #[test]
    fn s64_chrome_p7_keyboard_tour_omnibox() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P7 S64"));
        assert!(spec.contains("Control+l"));
        assert!(spec.contains("omnibox_keyboard_shortcut is off"));
    }

    #[test]
    fn s63_chrome_p7_keyboard_tour_shell_settings() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P7 S63"));
        assert!(spec.contains("shell-settings-panel"));
        assert!(spec.contains("shell_settings_keyboard_shortcut is off"));
    }

    #[test]
    fn s62_chrome_p7_keyboard_tour_active_download() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P7 S62"));
        assert!(spec.contains("shell_download_active_tab"));
        assert!(spec.contains("active_download_keyboard_shortcut is off"));
    }

    #[test]
    fn s61_chrome_p7_keyboard_tour_downloads_shelf() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P7 S61"));
        assert!(spec.contains("focus_download_shelf"));
        assert!(spec.contains("downloads_shelf_keyboard_shortcut is off"));
    }

    #[test]
    fn s60_chrome_p7_keyboard_tour_history() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P7 S60"));
        assert!(spec.contains("history-panel"));
        assert!(spec.contains("history_keyboard_shortcut is off"));
    }

    #[test]
    fn s59_chrome_p7_keyboard_tour_home() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P7 S59"));
        assert!(spec.contains("shell_navigate_home"));
        assert!(spec.contains("home_keyboard_shortcut is off"));
    }

    #[test]
    fn s58_chrome_p7_keyboard_tour_history_forward() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P7 S58"));
        assert!(spec.contains("shell_go_forward"));
        assert!(spec.contains("history_navigation_keyboard_shortcut is off"));
    }

    #[test]
    fn s57_chrome_p7_keyboard_tour_zoom() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P7 S57"));
        assert!(spec.contains("shell_zoom_reset"));
        assert!(spec.contains("zoom_keyboard_shortcut is off"));
    }

    #[test]
    fn s56_chrome_p7_keyboard_tour_site_permissions() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P7.md").is_file());
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P7 S56"));
        assert!(spec.contains("Control+Shift+e"));
        assert!(spec.contains("shell_site_permissions_panel"));
        assert!(spec.contains("site_permissions_keyboard_shortcut is off"));
    }

    #[test]
    fn s55_chrome_p6_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P6_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p6-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P6_MERGE.md")).expect("p6 merge");
        assert!(merge.contains("#629"));
        assert!(merge.contains("cursor/shell-chrome-p6-s54-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s54_chrome_p6_keyboard_tour_gates() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P6 S54 shortcut setting gates"));
        assert!(spec.contains("shell_reopen_closed_tab"));
        assert!(spec.contains("close_tab_keyboard_shortcut is off"));
    }

    #[test]
    fn s53_chrome_p6_keyboard_tour_close_settings() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("P6 S53") || spec.contains("S52–S5"));
        assert!(spec.contains("Control+w"));
        assert!(spec.contains("shell-settings-panel"));
    }

    #[test]
    fn s51_chrome_p5_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P5_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p5-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P5_MERGE.md")).expect("p5 merge");
        assert!(merge.contains("#624"));
        assert!(merge.contains("cursor/shell-chrome-p5-s50-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s49_zoom_keyboard_shortcut_persist_v38() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.zoom_keyboard_shortcut = false;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(!snap.shell_settings.zoom_keyboard_shortcut);
    }

    #[test]
    fn s48_history_navigation_keyboard_shortcut_persist_v37() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.history_navigation_keyboard_shortcut = false;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(!snap.shell_settings.history_navigation_keyboard_shortcut);
    }

    #[test]
    fn s47_close_tab_keyboard_shortcut_persist_v36() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.close_tab_keyboard_shortcut = false;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(!snap.shell_settings.close_tab_keyboard_shortcut);
    }

    #[test]
    fn s46_refresh_keyboard_shortcut_persist_v35() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.refresh_keyboard_shortcut = false;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(!snap.shell_settings.refresh_keyboard_shortcut);
    }

    #[test]
    fn s45_omnibox_keyboard_shortcut_persist_v34() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.omnibox_keyboard_shortcut = false;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(!snap.shell_settings.omnibox_keyboard_shortcut);
    }

    #[test]
    fn s44_find_in_page_keyboard_shortcut_persist_v33() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.find_in_page_keyboard_shortcut = false;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(!snap.shell_settings.find_in_page_keyboard_shortcut);
    }

    #[test]
    fn s43_active_download_keyboard_shortcut_persist_v32() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.active_download_keyboard_shortcut = false;
        shell.update_shell_settings(settings).unwrap();
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!(!snap.shell_settings.active_download_keyboard_shortcut);
    }

    #[test]
    fn s42_chrome_p4_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P4_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p4-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P4_MERGE.md")).expect("p4 merge");
        assert!(merge.contains("#614"));
        assert!(merge.contains("cursor/shell-chrome-p4-s41-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s21_default_zoom_new_tab_persist_v13() {
        let mut shell = ShellState::new();
        let mut settings = shell.shell_settings();
        settings.default_zoom_factor = 1.25;
        shell.update_shell_settings(settings).unwrap();
        let id = shell.new_tab("https://zoom-new-tab.example/").unwrap();
        let tab = shell.tabs.iter().find(|t| t.id == id).unwrap();
        assert!((tab.zoom_factor - 1.25).abs() < f32::EPSILON);
        assert!((shell.reset_active_zoom().unwrap() - 1.25).abs() < f32::EPSILON);
        let json = serde_json::to_string(&ShellPersistFile::from_state(&shell)).unwrap();
        let snap: ShellPersistFile = serde_json::from_str(&json).unwrap();
        assert_eq!(snap.version, PERSIST_VERSION);
        assert!((snap.shell_settings.default_zoom_factor - 1.25).abs() < f32::EPSILON);
        let mut restored = snap.into_state(IntegrationHub::new());
        let id2 = restored.new_tab("https://zoom-new-tab-2.example/").unwrap();
        let t2 = restored.tabs.iter().find(|t| t.id == id2).unwrap();
        assert!((t2.zoom_factor - 1.25).abs() < f32::EPSILON);
    }

    #[test]
    fn s20_chrome_p1_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P1_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p1-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P1_MERGE.md")).expect("p1 merge");
        assert!(merge.contains("#591"));
        assert!(merge.contains("cursor/shell-chrome-p1-s19-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s15_chrome_p0_merge_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P0_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-p0-merge.mjs")
            .is_file());
        assert!(root.join("scripts/verify-shell-chrome-p0.mjs").is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_CHROME_P0_MERGE.md")).expect("chrome merge");
        assert!(merge.contains("#586"));
        assert!(merge.contains("cursor/shell-chrome-p0-s14-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s11_merge_to_main_docs_and_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_PRODUCT_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-product-merge.mjs")
            .is_file());
        let merge =
            fs::read_to_string(root.join("docs/SHELL_PRODUCT_MERGE.md")).expect("merge doc");
        assert!(merge.contains("#581"));
        assert!(merge.contains("cursor/shell-product-s10-7ba5"));
        let check =
            fs::read_to_string(root.join(".github/workflows/check.yml")).expect("check yml");
        assert!(check.contains("verify-gha-pr-base-contract.mjs"));
        assert!(check.contains("cursor/**"));
    }

    #[test]
    fn s10_product_d100_doc_and_no_chrome_stubs() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let d100_path = root.join("docs/SHELL_PRODUCT_D100.md");
        assert!(d100_path.is_file());
        assert!(root.join("scripts/verify-shell-product-s10.mjs").is_file());
        let d100 = fs::read_to_string(&d100_path).expect("d100 doc");
        assert!(d100.contains("osr_cef_accelerated_stub"));
        assert!(d100.contains("Yasak tanımlayıcılar"));
        assert!(d100.contains("verify-shell-product-s10.mjs"));
        let product =
            fs::read_to_string(root.join("docs/SHELL_PRODUCT_100.md")).expect("product doc");
        assert!(product.contains("**S10**"));
        let lib_path = root.join("crates/lertiva-shell/src/lib.rs");
        let lib_full = fs::read_to_string(&lib_path).expect("lib.rs");
        let prod_end = lib_full.find("#[cfg(test)]").unwrap_or(lib_full.len());
        let lib_prod = &lib_full[..prod_end];
        assert!(
            !lib_prod.contains("fn bookmark_bar_stub"),
            "chrome bookmark stub fn in production lib.rs"
        );
    }

    #[test]
    fn s9_b21_playwright_keyboard_tour_assets() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("e2e/shell-keyboard-tour.spec.mjs").is_file());
        assert!(root.join("scripts/run-shell-keyboard-tour.mjs").is_file());
        assert!(root.join("playwright.config.mjs").is_file());
        let spec = fs::read_to_string(root.join("e2e/shell-keyboard-tour.spec.mjs")).expect("spec");
        assert!(spec.contains("keyboardTourInvokeLog"));
        assert!(spec.contains("S9 B2.1"));
    }

    #[test]
    fn s8_pin_and_reorder_persist() {
        let mut shell = ShellState::new();
        let second = shell.new_tab("https://example.org/").unwrap();
        let third = shell.new_tab("https://example.net/").unwrap();
        assert!(shell.toggle_pin_tab(second).unwrap());
        assert!(shell.tabs.iter().find(|t| t.id == second).unwrap().pinned);
        shell.reorder_tab(third, Some(1)).unwrap();
        assert_eq!(
            shell.tabs.iter().map(|t| t.id).collect::<Vec<_>>(),
            vec![second, third, 1]
        );
        assert!(shell.reorder_tab(1, Some(second)).is_err());
        let snapshot = ShellPersistFile::from_state(&shell);
        assert_eq!(snapshot.version, PERSIST_VERSION);
        let restored = snapshot.into_state(IntegrationHub::new());
        assert!(
            restored
                .tabs
                .iter()
                .find(|t| t.id == second)
                .unwrap()
                .pinned
        );
    }

    #[test]
    fn s7_omnibox_history_navigate_suggest_and_persist() {
        let mut shell = ShellState::new();
        shell.navigate_active("https://example.com/").unwrap();
        shell
            .set_document_title_from_renderer(shell.active_tab_id, "Example Domain")
            .unwrap();
        shell.navigate_active("https://mozilla.org/").unwrap();
        let sug = shell.omnibox_suggestions("example", 5);
        assert!(sug.items.iter().any(|i| i.url.contains("example.com")));
        let snapshot = ShellPersistFile::from_state(&shell);
        assert_eq!(snapshot.version, PERSIST_VERSION);
        assert_eq!(snapshot.omnibox_history.len(), 2);
        let restored = snapshot.into_state(IntegrationHub::new());
        let moz_hits = restored
            .omnibox_suggestions("moz", 5)
            .items
            .iter()
            .filter(|i| matches!(i.source, OmniboxSuggestionSource::History))
            .count();
        assert_eq!(moz_hits, 1);
        shell.add_bookmark_active_tab().unwrap();
        let mixed = shell.omnibox_suggestions("", 10);
        assert!(!mixed.items.is_empty());
    }

    #[test]
    fn s6_sanitize_download_filename_from_url() {
        assert_eq!(
            sanitize_download_filename("", "https://cdn.example/assets/report.pdf?x=1"),
            "report.pdf"
        );
        assert_eq!(
            sanitize_download_filename("my/file", "https://example.com/"),
            "my_file"
        );
    }

    #[test]
    fn s5_tab_group_create_persist_and_collapsed_strip() {
        let mut shell = ShellState::new();
        let second = shell.new_tab("https://example.org/").unwrap();
        shell.activate_tab(second).unwrap();
        let group = shell.create_tab_group("Research").unwrap();
        assert_eq!(group.label, "Research");
        assert_eq!(shell.active_tab().unwrap().group_id, Some(group.id));
        let third = shell.new_tab("https://example.net/").unwrap();
        assert_eq!(
            shell.tabs.iter().find(|t| t.id == third).unwrap().group_id,
            Some(group.id)
        );
        assert_eq!(shell.tab_summaries().len(), 3);
        shell.toggle_tab_group_collapsed(group.id).unwrap();
        assert_eq!(shell.tab_summaries().len(), 2);
        shell.ungroup_tab(second).unwrap();
        assert_eq!(shell.tab_summaries().len(), 3);
        let snapshot = ShellPersistFile::from_state(&shell);
        assert_eq!(snapshot.version, PERSIST_VERSION);
        let restored = snapshot.into_state(IntegrationHub::new());
        assert_eq!(restored.tab_groups.len(), 1);
        assert_eq!(
            restored
                .tabs
                .iter()
                .find(|t| t.id == third)
                .and_then(|t| t.group_id),
            Some(group.id)
        );
    }

    #[test]
    fn s4_renderer_zoom_roundtrip_via_bridge() {
        use lertiva_bridge::{navigate_in_memory, set_zoom_in_memory};
        set_zoom_in_memory(88, "https://example.com/", 2.0).unwrap();
        let nav = navigate_in_memory(88, "https://example.com/").unwrap();
        assert!((nav.zoom_factor - 2.0).abs() < f32::EPSILON);
        assert_eq!(nav.frame_width, 1600);
    }

    #[test]
    fn s4_shell_zoom_adjust_and_persist() {
        let mut shell = ShellState::new();
        assert!((shell.adjust_active_zoom(0.25).unwrap() - 1.25).abs() < f32::EPSILON);
        shell.reset_active_zoom().unwrap();
        assert!((shell.active_zoom_factor() - 1.0).abs() < f32::EPSILON);
        shell.set_active_zoom(1.5).unwrap();
        let snapshot = ShellPersistFile::from_state(&shell);
        let restored = snapshot.into_state(IntegrationHub::new());
        assert!((restored.active_zoom_factor() - 1.5).abs() < f32::EPSILON);
    }

    #[test]
    fn s3_find_in_page_local_and_renderer_status() {
        let mut shell = ShellState::new();
        shell.tabs[0].title = "Example Domain".into();
        let local = shell
            .find_in_page_active_local("example", true, false)
            .unwrap();
        assert!(local.match_count >= 1);
        assert!(!local.renderer_sourced);
        shell
            .apply_active_find_from_renderer(&FindInPageResult {
                query: "example".into(),
                match_count: 4,
                active_match: 2,
                final_update: true,
            })
            .unwrap();
        let st = shell.find_in_page_status();
        assert_eq!(st.active_match, 2);
        assert!(st.renderer_sourced);
        assert!(st.bar_open);
        shell.close_find_in_page();
        assert!(!shell.find_in_page_status().bar_open);
    }

    #[test]
    fn s2_persist_v1_migrates_without_history() {
        let legacy = ShellPersistFile {
            version: 1,
            active_tab_id: 1,
            next_id: 2,
            tabs: vec![PersistedTabV2 {
                id: 1,
                title: "Ex".into(),
                web_url: Some("https://example.com/".into()),
                lertiva_url: None,
                lertiva_preview: None,
                zoom_factor: 1.0,
                nav_history_urls: Vec::new(),
                nav_history_index: 0,
                group_id: None,
                pinned: false,
            }],
            bookmarks: Vec::new(),
            tab_groups: Vec::new(),
            next_group_id: 1,
            downloads: Vec::new(),
            next_download_id: 1,
            omnibox_history: Vec::new(),
            closed_tabs: Vec::new(),
            bookmark_nodes: Vec::new(),
            next_bookmark_id: 1,
            site_permissions: Vec::new(),
            shell_settings: ShellSettings::default(),
            site_zoom: HashMap::new(),
        };
        let loaded = legacy.into_state(IntegrationHub::new());
        assert_eq!(loaded.tabs.len(), 1);
        assert_eq!(loaded.tabs[0].nav_history.entries.len(), 1);
    }

    /// B2 smoke: aç → HTTPS navigate → yeni sekme → kapat → yenile.
    /// C2 — back/forward stack matches Chrome-like minimal session history.
    #[test]
    fn c2_shell_competitor_gate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join("docs/SHELL_CHROME_P50_MERGE.md").is_file());
        assert!(root
            .join("scripts/verify-shell-chrome-program-complete.mjs")
            .is_file());
        let mut shell = ShellState::new();
        shell.navigate_active("https://example.com/").unwrap();
        shell.navigate_active("https://example.org/").unwrap();
        shell.go_back_active().unwrap();
        let tab = shell.active_tab().unwrap();
        let TabKind::Web(url) = &tab.kind else {
            panic!("expected web");
        };
        assert_eq!(url.host, "example.com");
        shell.go_forward_active().unwrap();
        let tab = shell.active_tab().unwrap();
        let TabKind::Web(url) = &tab.kind else {
            panic!("expected web");
        };
        assert_eq!(url.host, "example.org");
        assert!(
            crate::cpf4_shell_chrome_100_w1_ready(),
            "CPF-4 Chrome %100 W1 trailing toggles"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w2_ready(),
            "CPF-4 Chrome %100 W2 tab strip micro-UX"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w3_ready(),
            "CPF-4 Chrome %100 W3 omnibox path / suggestions"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w4_ready(),
            "CPF-4 Chrome %100 W4 session restore operator green"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w5_ready(),
            "CPF-4 Chrome %100 W5 profiles settings hub"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w6_ready(),
            "CPF-4 Chrome %100 W6 multi-window chrome"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w7_ready(),
            "CPF-4 Chrome %100 W7 downloads bookmark field polish"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w8_ready(),
            "CPF-4 Chrome %100 W8 felt rubric program signoff"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w9_ready(),
            "CPF-4 Chrome %100 W9 settings depth"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w10_ready(),
            "CPF-4 Chrome %100 W10 multi-window golden"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w11_ready(),
            "CPF-4 Chrome %100 W11 tab context motion"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w12_ready(),
            "CPF-4 Chrome %100 W12 edge toast"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w13_ready(),
            "CPF-4 Chrome %100 W13 UI depth"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w14_ready(),
            "CPF-4 Chrome %100 W14 real program signoff"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w15_ready(),
            "CPF-4 Chrome %100 W15 tab advanced parity"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w16_ready(),
            "CPF-4 Chrome %100 W16 omnibox advanced parity"
        );
        assert!(
            crate::cpf4_shell_chrome_100_w17_ready(),
            "CPF-4 Chrome %100 W17 session advanced parity"
        );
        assert!(
            crate::cpf4_a11y_advanced::cpf4_shell_chrome_100_w18_ready(),
            "CPF-4 Chrome %100 W18 a11y advanced parity"
        );
        assert!(
            crate::cpf4_settings_advanced::cpf4_shell_chrome_100_w19_ready(),
            "CPF-4 Chrome %100 W19 settings advanced parity"
        );
        assert!(
            crate::cpf4_multi_window_advanced::cpf4_shell_chrome_100_w20_ready(),
            "CPF-4 Chrome %100 W20 multi-window advanced parity"
        );
        assert!(
            cpf4_shell_chrome_100_real_program_ready(),
            "CPF-4 Chrome %100 W21 downloads/bookmarks advanced parity + reel program"
        );
    }

    #[test]
    fn b2_navigation_smoke() {
        let mut shell = ShellState::new();
        shell.navigate_active("example.com").unwrap();
        let second = shell.new_tab("https://example.org/").unwrap();
        shell.activate_tab(second).unwrap();
        shell.close_tab(second).unwrap();
        shell.refresh_active().unwrap();
        let tab = shell.active_tab().unwrap();
        let TabKind::Web(url) = &tab.kind else {
            panic!("expected web");
        };
        assert_eq!(url.host, "example.com");
    }

    #[test]
    fn b6_lertiva_zip_arc_page_roundtrip() {
        let hub = lertiva_integration_bootstrap::default_hub();
        let mut shell = ShellState::with_integrations(hub);
        shell
            .navigate_active("lertiva://zip/preview/bundle.zip")
            .unwrap();
        shell.navigate_active("lertiva://arc/graph").unwrap();
        let arc = shell.active_tab().unwrap();
        let TabKind::Lertiva { preview_json, .. } = &arc.kind else {
            panic!("expected arc lertiva tab");
        };
        assert!(preview_json.contains("lertiva-arc"));
        shell.navigate_active("lertiva://page/edit?doc=42").unwrap();
        let page = shell.active_tab().unwrap();
        let TabKind::Lertiva { preview_json, .. } = &page.kind else {
            panic!("expected page tab");
        };
        assert!(preview_json.contains("42"));
    }

    #[test]
    fn b2_persist_path_platform_default() {
        let _g = ENV_LOCK.lock().unwrap();
        std::env::remove_var("LERTIVAINT_SHELL_STATE");
        #[cfg(target_os = "windows")]
        {
            let appdata =
                std::env::temp_dir().join(format!("lertiva-appdata-{}", std::process::id()));
            std::env::set_var("APPDATA", &appdata);
            let path = persist_path_for_profile(DEFAULT_PROFILE_ID).expect("persist path");
            assert_eq!(
                path,
                appdata
                    .join("lertivaint")
                    .join("profiles")
                    .join("default")
                    .join("shell-state.json")
            );
            std::env::remove_var("APPDATA");
        }
        #[cfg(not(target_os = "windows"))]
        {
            let xdg = std::env::temp_dir().join(format!("lertiva-xdg-{}", std::process::id()));
            let _env = ShellTestEnvScratch::new(&xdg);
            let path = persist_path_for_profile(DEFAULT_PROFILE_ID).expect("persist path");
            assert_eq!(
                path,
                xdg.join("lertivaint")
                    .join("profiles")
                    .join("default")
                    .join("shell-state.json")
            );
        }
    }

    #[test]
    fn b2_persist_default_on_roundtrip() {
        let _g = ENV_LOCK.lock().unwrap();
        let path =
            std::env::temp_dir().join(format!("lertiva-shell-b2-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        std::env::set_var("LERTIVAINT_SHELL_STATE", &path);
        std::env::remove_var("LERTIVAINT_SHELL_PERSIST");

        let mut shell = ShellState::new();
        shell.navigate_active("https://example.com/").unwrap();
        shell.new_tab("https://example.org/").unwrap();
        shell.persist_if_enabled();
        assert!(path.is_file());

        let hub = lertiva_integration_bootstrap::default_hub();
        let loaded = ShellState::load_persisted_or_default(hub);
        assert_eq!(loaded.tabs.len(), 2);
        assert!(loaded
            .tabs
            .iter()
            .any(|t| matches!(&t.kind, TabKind::Web(u) if u.host == "example.org")));

        std::env::remove_var("LERTIVAINT_SHELL_STATE");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn ud24_macos_beta_sites_fixture() {
        let raw = include_str!("../../../testdata/cef/macos-beta-sites.json");
        let v: serde_json::Value = serde_json::from_str(raw).expect("macos-beta-sites.json");
        let urls = v["urls"].as_array().expect("urls array");
        assert!(urls.len() >= 10);
        assert!(urls
            .iter()
            .any(|u| u.as_str() == Some("https://example.com/")));
    }

    #[test]
    fn dbeta4_macos_beta_sites_minimum() {
        let doc = include_str!("../../../docs/MACOS_BETA_SITES.md");
        let urls = doc.lines().filter(|l| l.contains("https://")).count();
        assert!(
            urls >= 10,
            "MACOS_BETA_SITES.md needs at least 10 HTTPS URLs for beta acceptance"
        );
    }
}
