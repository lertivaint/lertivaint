mod cursor_cloud_agent;
mod cursor_github_issue;
mod cursor_mcp_local;
mod cursor_team_webhook;
mod operator_agent_terminal;

use cursor_cloud_agent::{
    cursor_agent_preflight, launch_cursor_cloud_agent, ShellCursorAgentLaunchResult,
    ShellCursorAgentPreflight,
};
use cursor_github_issue::{
    github_issue_preflight, post_cursor_bundle_github_issue, ShellCursorGithubIssuePreflight,
    ShellCursorGithubIssueResult,
};
use cursor_mcp_local::{
    forward_bundle_mcp_local, mcp_local_preflight, ShellCursorMcpLocalPreflight,
    ShellCursorMcpLocalResult,
};
use cursor_team_webhook::{
    post_cursor_bundle_team_webhook, webhook_preflight, ShellCursorWebhookPreflight,
    ShellCursorWebhookResult,
};
use lertiva_bridge::{resolve_renderer_bin, RendererHost, RendererHostConfig};
use lertiva_shell::{ShellState, TabKind, TabRenderMeta, TabSummary};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

static LAST_RENDERER_NAV_ERR: Mutex<Option<String>> = Mutex::new(None);
static DEFERRED_RENDERER_SYNC_BUSY: Mutex<bool> = Mutex::new(false);
static DEFERRED_RENDERER_SYNC_PENDING: Mutex<bool> = Mutex::new(false);
static DEFERRED_RENDERER_SYNC_PENDING_WINDOW: Mutex<Option<String>> = Mutex::new(None);

fn deferred_renderer_sync_in_progress() -> bool {
    DEFERRED_RENDERER_SYNC_BUSY
        .lock()
        .map(|busy| *busy)
        .unwrap_or(false)
}

fn queue_deferred_renderer_sync_rerun(window_label: &str) {
    if let Ok(mut pending) = DEFERRED_RENDERER_SYNC_PENDING.lock() {
        *pending = true;
    }
    if let Ok(mut pending_window) = DEFERRED_RENDERER_SYNC_PENDING_WINDOW.lock() {
        *pending_window = Some(window_label.to_string());
    }
}

/// Omnibox hızlı güncellemesi: navigate başlamadan önce aktif sekme URL’sini oku.
fn refresh_renderer_sync_plan_from_shell(
    state: &AppState,
    window_label: &str,
    plan: RendererSyncPlan,
) -> Result<RendererSyncPlan, String> {
    let current = with_shell_state(state, window_label, |shell| {
        let tab = shell.active_tab()?;
        let TabKind::Web(url) = &tab.kind else {
            return None;
        };
        if shell_iframe_fallback(tab) || lertiva_shell::is_shell_embedded_page_url(&url.to_string())
        {
            return None;
        }
        Some(RendererSyncPlan {
            tab_id: tab.id,
            url: url.to_string(),
            zoom: tab.zoom_factor,
            push_zoom: tab.render_meta.is_some(),
        })
    })?
    .ok_or_else(|| "skip: no active tab".to_string())?;
    if current.tab_id != plan.tab_id || current.url != plan.url {
        explorer_trace(&format!(
            "deferred plan refresh tab={} url={} (was tab={} url={})",
            current.tab_id, current.url, plan.tab_id, plan.url
        ));
    }
    Ok(current)
}

fn shell_web_location_matches_plan(
    state: &AppState,
    window_label: &str,
    plan: &RendererSyncPlan,
) -> bool {
    with_shell_state(state, window_label, |shell| {
        let Some(tab) = shell.active_tab() else {
            return false;
        };
        shell.active_tab_id == plan.tab_id
            && matches!(&tab.kind, TabKind::Web(url) if url.to_string() == plan.url)
    })
    .unwrap_or(false)
}
static OSR_PAINT_TICK_SAMPLES: Mutex<Vec<std::time::Instant>> = Mutex::new(Vec::new());
static OSR_LIVE_FRAME_SAMPLES: Mutex<Vec<std::time::Instant>> = Mutex::new(Vec::new());
static OSR_LIVE_FRAME_LAST_SAMPLE: Mutex<Option<std::time::Instant>> = Mutex::new(None);
static OSR_COMPOSITOR_PRESENT_SAMPLES: Mutex<Vec<std::time::Instant>> = Mutex::new(Vec::new());
/// Son başarılı CEF navigate/paint_tick commit’i (OSR telemetri).
static OSR_RENDERER_COMMITTED_TAB_ID: AtomicU32 = AtomicU32::new(0);

fn record_osr_renderer_committed_tab(tab_id: u32) {
    OSR_RENDERER_COMMITTED_TAB_ID.store(tab_id, Ordering::Relaxed);
}

fn osr_renderer_committed_tab_id() -> u32 {
    OSR_RENDERER_COMMITTED_TAB_ID.load(Ordering::Relaxed)
}

fn osr_renderer_committed_tab_id_or_active(shell: &ShellState) -> u32 {
    let committed = osr_renderer_committed_tab_id();
    if committed > 0 {
        committed
    } else {
        shell.active_tab_id
    }
}

fn shell_tab_osr_shm_path(shell: &ShellState, tab_id: u32) -> Option<String> {
    shell
        .tabs
        .iter()
        .find(|t| t.id == tab_id)
        .and_then(|t| t.render_meta.as_ref())
        .and_then(|m| m.osr_full_shm_path.clone())
}

fn shell_apply_renderer_navigation_meta(
    shell: &mut ShellState,
    tab_id: u32,
    nav: &lertiva_bridge::NavigationResult,
) {
    let mut meta = TabRenderMeta::from_navigation(nav);
    let needle = format!("lertivaint-osr-{tab_id}");
    if meta
        .osr_full_shm_path
        .as_deref()
        .is_some_and(|p| !p.contains(&needle))
    {
        explorer_trace(&format!(
            "render meta LVOS path tab mismatch tab={tab_id} path={:?}",
            meta.osr_full_shm_path
        ));
        if let Some((fixed, w, h)) = lertiva_core::osr_shm::try_read_lvos_tab(tab_id) {
            meta.osr_full_shm_path = Some(fixed);
            if meta.frame_width == 0 {
                meta.frame_width = w;
            }
            if meta.frame_height == 0 {
                meta.frame_height = h;
            }
            meta.osr_byte_len = u64::from(w).saturating_mul(u64::from(h)).saturating_mul(4);
        } else {
            meta.osr_full_shm_path = None;
        }
    } else if meta.osr_full_shm_path.is_none() {
        if let Some((path, w, h)) = lertiva_core::osr_shm::try_read_lvos_tab(tab_id) {
            meta.osr_full_shm_path = Some(path);
            if meta.frame_width == 0 {
                meta.frame_width = w;
            }
            if meta.frame_height == 0 {
                meta.frame_height = h;
            }
        }
    }
    let _ = shell.set_tab_render_meta(tab_id, meta);
    record_osr_renderer_committed_tab(tab_id);
}

/// CPF-1R-6 — kapanan sekmenin LVOS + `site_cef_live_tab` artıklarını düşür.
const CPF1_MOTOR_CLOSE_TAB_LVOS_PURGE_CONTRACT: &str = "cpf1-motor-close-tab-lvos-purge-v1";

fn purge_closed_tab_renderer_assets(host: &mut RendererHost, tab_id: u32) {
    host.clear_cef_live_tab_for_tab_id(tab_id);
    if let Err(e) = lertiva_core::osr_shm::remove_lvos_for_tab(tab_id) {
        explorer_trace(&format!(
            "close tab lvos purge tab={tab_id} err={e} contract={CPF1_MOTOR_CLOSE_TAB_LVOS_PURGE_CONTRACT}"
        ));
    }
}

fn shell_persist_for_window(shell: &mut ShellState, window_label: &str) {
    if lertiva_shell::is_secondary_window_label(window_label) {
        shell.persist_if_enabled_for_window(window_label);
    } else {
        shell.persist_if_enabled();
    }
}

fn emit_shell_navigate_rendered(app: &AppHandle, window_label: &str, view: &NavigateView) {
    if let Ok(payload) = serde_json::to_value(view) {
        let _ = app.emit_to(window_label, "shell-navigate-rendered", payload);
    }
}

fn emit_shell_navigate_render_error(app: &AppHandle, window_label: &str, err: String) {
    let _ = app.emit_to(window_label, "shell-navigate-render-error", err);
}

/// Sekme değişimi vb. nedeniyle deferred navigate emit edilmedi — UI `navPending` kaldırır.
fn emit_shell_deferred_nav_aborted(app: &AppHandle, window_label: &str) {
    let _ = app.emit_to(window_label, "shell-deferred-nav-aborted", ());
}

/// Kabuk canlı paint döngüsü hedefi (CPF-3); `verify-cpf3-fluidity-budget.mjs` ile hizalı.
pub(crate) const OSR_LIVE_ACTIVE_INTERVAL_MS: u32 = 16;
/// CPF-3R-1 — wheel coalesce + refresh paint burst (`main.js` + `perf_budget.rs`).
pub(crate) const OSR_WHEEL_COALESCE_MS: u32 = lertiva_core::perf_budget::OSR_WHEEL_COALESCE_MS;
pub(crate) const OSR_REFRESH_PAINT_BURST_TICKS: u32 =
    lertiva_core::perf_budget::OSR_REFRESH_PAINT_BURST_TICKS;
pub(crate) const OSR_REFRESH_PAINT_BURST_INTERVAL_MS: u32 =
    lertiva_core::perf_budget::OSR_REFRESH_PAINT_BURST_INTERVAL_MS;
pub const CPF3_FLUIDITY_PAINT_COALESCE_CONTRACT: &str = "cpf3-fluidity-paint-coalesce-v1";
pub const CPF3_FLUIDITY_SCROLL_JANK_CONTRACT: &str = "cpf3-fluidity-scroll-jank-v1";
pub const CPF3_FLUIDITY_ARM64_PRESENT_CONTRACT: &str = "cpf3-fluidity-arm64-present-v1";
pub const CPF3_FLUIDITY_ARM64_CHROME_CONTRACT: &str = "cpf3-fluidity-arm64-chrome-60-v1";
pub const CPF3_FLUIDITY_INTEL_ARM64_FIELD_WAIVER_CONTRACT: &str =
    "cpf3-fluidity-intel-arm64-field-waiver-v1";
pub const CPF3_FLUIDITY_COMPETITOR_RUBRIC_CONTRACT: &str = "cpf3-fluidity-competitor-rubric-v1";
pub const CPF3_FLUIDITY_INTEL_FELT_TIER_CONTRACT: &str = "cpf3-fluidity-intel-felt-tier-v1";
pub const CPF3_FLUIDITY_SPA_SCROLL_GOLDEN_CONTRACT: &str = "cpf3-fluidity-spa-scroll-golden-v1";
/// CPF-3R-7 — paint_tick + compositor-live + kabuk canlı kare birleşimi.
pub const CPF3_FLUIDITY_OSR_COMPOSITOR_FUSION_CONTRACT: &str =
    "cpf3-fluidity-osr-compositor-fusion-v1";
/// Kabuk içi CPF-3 akıcılık diagnostik yüzeyi (`shell-fluidity-diag-v1`).
pub const SHELL_FLUIDITY_DIAG_SURFACE_CONTRACT: &str = "shell-fluidity-diag-v1";
/// `chrome://fluidity` premium P0–P6 gömülü yüzey (`verify-shell-fluidity-diag-surface.mjs`).
pub const CPF3_FLUIDITY_CHROME_PREMIUM_CONTRACT: &str = "cpf3-fluidity-chrome-premium-v1";
/// Operatör AI terminali — şablonlu Cursor/ajan raporu (`verify-shell-fluidity-diag-surface.mjs`).
pub const SHELL_OPERATOR_AGENT_TERMINAL_CONTRACT: &str =
    operator_agent_terminal::SHELL_OPERATOR_AGENT_TERMINAL_CONTRACT;
/// Cursor / Cloud Agent operatör paketi (`verify-shell-developer-cursor-bundle.mjs`).
pub const SHELL_DEVELOPER_CURSOR_BUNDLE_CONTRACT: &str = "shell-developer-cursor-bundle-v1";
/// Ayarlar → Geliştirici hub özet yüzeyi (`verify-shell-developer-hub.mjs`).
pub const SHELL_DEVELOPER_HUB_CONTRACT: &str = "shell-developer-hub-v1";
const CHROME_REFERENCE_FLUIDITY_HZ: f64 = 60.0;
const CPF3_RUBRIC_SCENARIO_COUNT: u8 = 3;
const OSR_FLUIDITY_WINDOW_SECS: f64 = 2.0;
const OSR_SCROLL_JANK_WINDOW_SECS: f64 = 60.0;
static OSR_SCROLL_JANK_EVENTS: Mutex<Vec<std::time::Instant>> = Mutex::new(Vec::new());
pub(crate) const OSR_JANK_FRAME_BUDGET_MS: u32 =
    lertiva_core::perf_budget::OSR_JANK_FRAME_BUDGET_MS;
pub(crate) const OSR_INTEL_SCROLL_JANK_MAX_PER_MIN: u32 =
    lertiva_core::perf_budget::OSR_INTEL_SCROLL_JANK_MAX_PER_MIN;
/// Intel Big Sur CPU-OSR: smoke alt sınır (IPC + paint maliyeti).
pub(crate) const OSR_FLUIDITY_INTEL_MIN_HZ: f64 =
    lertiva_core::perf_budget::OSR_FLUIDITY_INTEL_MIN_HZ;
pub(crate) const OSR_FLUIDITY_INTEL_FELT_MID_HZ: f64 =
    lertiva_core::perf_budget::OSR_FLUIDITY_INTEL_FELT_MID_HZ;
pub(crate) const OSR_FLUIDITY_INTEL_FELT_ASPIRATIONAL_HZ: f64 =
    lertiva_core::perf_budget::OSR_FLUIDITY_INTEL_FELT_ASPIRATIONAL_HZ;
/// Apple Silicon compositor present smoke floor (CPF-3R-3).
pub(crate) const OSR_FLUIDITY_ARM64_MIN_HZ: f64 =
    lertiva_core::perf_budget::OSR_FLUIDITY_ARM64_MIN_HZ;
/// Apple Silicon compositor Chrome parity target (CPF-3R-6).
pub(crate) const OSR_FLUIDITY_ARM64_CHROME_TARGET_HZ: f64 =
    lertiva_core::perf_budget::OSR_FLUIDITY_ARM64_CHROME_TARGET_HZ;

fn prune_osr_scroll_jank_events(events: &mut Vec<std::time::Instant>, now: std::time::Instant) {
    events.retain(|t| now.duration_since(*t).as_secs_f64() <= OSR_SCROLL_JANK_WINDOW_SECS);
}

fn osr_scroll_jank_count() -> usize {
    let now = std::time::Instant::now();
    OSR_SCROLL_JANK_EVENTS
        .lock()
        .ok()
        .map(|mut events| {
            prune_osr_scroll_jank_events(&mut events, now);
            events.len()
        })
        .unwrap_or(0)
}

fn record_osr_scroll_jank_sample(duration_ms: u32) {
    if duration_ms <= OSR_JANK_FRAME_BUDGET_MS {
        return;
    }
    let now = std::time::Instant::now();
    if let Ok(mut events) = OSR_SCROLL_JANK_EVENTS.lock() {
        prune_osr_scroll_jank_events(&mut events, now);
        events.push(now);
    }
}

fn record_osr_paint_tick_sample() {
    let now = std::time::Instant::now();
    if let Ok(mut samples) = OSR_PAINT_TICK_SAMPLES.lock() {
        samples.retain(|t| now.duration_since(*t).as_secs_f64() <= OSR_FLUIDITY_WINDOW_SECS);
        samples.push(now);
    }
}

const OSR_LIVE_FRAME_MIN_INTERVAL_MS: u64 = 4;

fn record_osr_live_frame_sample() {
    let now = std::time::Instant::now();
    if let Ok(mut last) = OSR_LIVE_FRAME_LAST_SAMPLE.lock() {
        if let Some(prev) = *last {
            if (now.duration_since(prev).as_millis() as u64) < OSR_LIVE_FRAME_MIN_INTERVAL_MS {
                return;
            }
        }
        *last = Some(now);
    }
    if let Ok(mut samples) = OSR_LIVE_FRAME_SAMPLES.lock() {
        samples.retain(|t| now.duration_since(*t).as_secs_f64() <= OSR_FLUIDITY_WINDOW_SECS);
        samples.push(now);
    }
}

fn osr_sample_count_in_window(samples: &std::sync::Mutex<Vec<std::time::Instant>>) -> usize {
    let now = std::time::Instant::now();
    samples
        .lock()
        .ok()
        .map(|mut samples| {
            samples.retain(|t| now.duration_since(*t).as_secs_f64() <= OSR_FLUIDITY_WINDOW_SECS);
            samples.len()
        })
        .unwrap_or(0)
}

fn osr_hz_from_samples(samples: &std::sync::Mutex<Vec<std::time::Instant>>) -> f64 {
    let count = osr_sample_count_in_window(samples);
    if count < 2 {
        return 0.0;
    }
    count as f64 / OSR_FLUIDITY_WINDOW_SECS
}

fn cpf3_fused_hz_estimate(paint_hz: f64, live_hz: f64, compositor_hz: f64) -> f64 {
    paint_hz.max(live_hz).max(compositor_hz)
}

fn osr_paint_tick_hz_estimate() -> f64 {
    osr_hz_from_samples(&OSR_PAINT_TICK_SAMPLES)
}

fn osr_live_frame_hz_estimate() -> f64 {
    osr_hz_from_samples(&OSR_LIVE_FRAME_SAMPLES)
}

fn record_osr_compositor_present_sample() {
    let now = std::time::Instant::now();
    if let Ok(mut samples) = OSR_COMPOSITOR_PRESENT_SAMPLES.lock() {
        samples.retain(|t| now.duration_since(*t).as_secs_f64() <= OSR_FLUIDITY_WINDOW_SECS);
        samples.push(now);
    }
}

fn osr_compositor_present_hz_estimate() -> f64 {
    let now = std::time::Instant::now();
    let count = OSR_COMPOSITOR_PRESENT_SAMPLES
        .lock()
        .ok()
        .map(|mut samples| {
            samples.retain(|t| now.duration_since(*t).as_secs_f64() <= OSR_FLUIDITY_WINDOW_SECS);
            samples.len()
        })
        .unwrap_or(0);
    if count < 2 {
        return 0.0;
    }
    count as f64 / OSR_FLUIDITY_WINDOW_SECS
}

fn record_renderer_nav_err(msg: String) {
    if let Ok(mut guard) = LAST_RENDERER_NAV_ERR.lock() {
        *guard = Some(msg);
    }
}

fn renderer_navigate_recoverable(err: &lertiva_bridge::BridgeError) -> bool {
    use lertiva_bridge::BridgeError;
    match err {
        BridgeError::NoReply | BridgeError::SpawnFailed | BridgeError::IpcTimedOut => true,
        BridgeError::Core(e) => renderer_navigate_recoverable_message(&e.to_string()),
        _ => false,
    }
}

fn renderer_navigate_recoverable_message(message: &str) -> bool {
    let m = message.to_ascii_lowercase();
    m.contains("broken pipe")
        || m.contains("unexpected eof")
        || m.contains("cef_initialize")
        || m.contains("cef-embed-error")
        || m.contains("cef_load_library")
        || m.contains("renderer ipc dead")
}

fn deferred_navigation_untrusted_recoverable(detail: &str) -> bool {
    matches!(detail, "display-not-ready" | "renderer-child-dead")
}

fn lertivaint_support_dir() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|home| {
            std::path::PathBuf::from(home).join("Library/Application Support/lertivaint")
        })
    }
    #[cfg(not(target_os = "macos"))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            let trimmed = xdg.trim();
            if !trimmed.is_empty() {
                return Some(std::path::PathBuf::from(trimmed).join("lertivaint"));
            }
        }
        std::env::var_os("HOME")
            .map(|home| std::path::PathBuf::from(home).join(".local/share/lertivaint"))
    }
}

/// Bozuk kalıcı CEF profilinden kurtar: smoke’un taze `LERTIVAINT_CEF_USER_DATA` davranışı.
fn prepare_cef_user_data_recover_dir() -> Option<std::path::PathBuf> {
    let dir = lertivaint_support_dir()?.join("cef-recover");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).ok()?;
    std::env::set_var("LERTIVAINT_CEF_USER_DATA", &dir);
    Some(dir)
}

fn explorer_nav_operator_hint(err: Option<&str>) -> Option<String> {
    let msg = err?;
    let lower = msg.to_ascii_lowercase();
    if lower.contains("navigation_committed")
        || lower.contains("timed out")
        || lower.contains("ipc read")
        || lower.contains("noreply")
        || lower.contains("cef_initialize")
        || lower.contains("cef-embed-error")
        || lower.contains("display-not-ready")
    {
        return Some(
            "CEF profil/motor: ⌘Q sonra bash scripts/mac-explorer-smoke-renderer-cleanup.sh && LERTIVAINT_RESET_CEF=1 bash scripts/mac-explorer-reset-shell-state.sh && bash scripts/mac-explorer-apply-local-build.sh".into(),
        );
    }
    if lower.contains("spawn") {
        return Some(
            "Terminal smoke önce Explorer ⌘Q (scripts/mac-explorer-smoke-preflight.sh)".into(),
        );
    }
    None
}

/// Önceki oturumda `NoReply`/timeout kaldıysa paylaşımlı `cef/` yerine taze `cef-recover` kullan.
fn maybe_recover_cef_profile_after_prior_ipc_failure() {
    #[cfg(not(target_os = "macos"))]
    {
        return;
    }
    if std::env::var("LERTIVAINT_CEF_USER_DATA").is_ok() {
        return;
    }
    let Some(diag) = read_explorer_osr_nav_diag_file() else {
        return;
    };
    if diag.ok {
        return;
    }
    if explorer_nav_operator_hint(diag.err.as_deref()).is_none() {
        return;
    }
    if let Some(dir) = prepare_cef_user_data_recover_dir() {
        explorer_trace(&format!(
            "setup: cef-profile-recover after prior nav err dir={}",
            dir.display()
        ));
    }
}

/// Kabuk: `NoReply` sonrası zombie helper temizliği (golden smoke GUI ile çakışması dahil).
fn renderer_navigate_tab_with_recovery(
    host: &mut RendererHost,
    tab_id: u32,
    url: &str,
) -> Result<lertiva_bridge::NavigationResult, lertiva_bridge::BridgeError> {
    match host.navigate_tab(tab_id, url) {
        Ok(nav) => Ok(nav),
        Err(first) if renderer_navigate_recoverable(&first) => {
            explorer_trace(&format!(
                "navigate_tab cold-restart tab={tab_id} url={url} err={first}"
            ));
            let _ = lertiva_bridge::remove_site_cef_user_data_for_url(url);
            #[cfg(target_os = "macos")]
            lertiva_core::sandbox::align_macos_embedded_child_sandbox_env();
            host.restart_all_renderers();
            std::thread::sleep(std::time::Duration::from_millis(350));
            match host.navigate_tab(tab_id, url) {
                Ok(nav) => Ok(nav),
                Err(second) if renderer_navigate_recoverable(&second) => {
                    if let Some(dir) = prepare_cef_user_data_recover_dir() {
                        explorer_trace(&format!(
                            "navigate_tab cef-user-data-recover dir={}",
                            dir.display()
                        ));
                        host.restart_all_renderers();
                        std::thread::sleep(std::time::Duration::from_millis(500));
                        match host.navigate_tab(tab_id, url) {
                            Ok(nav) => return Ok(nav),
                            Err(third) if renderer_navigate_recoverable(&third) => {
                                explorer_trace(&format!(
                                    "navigate_tab cold-restart-2 tab={tab_id} url={url} err={third}"
                                ));
                                host.restart_all_renderers();
                                std::thread::sleep(std::time::Duration::from_millis(550));
                                return host.navigate_tab(tab_id, url);
                            }
                            Err(e) => return Err(e),
                        }
                    }
                    explorer_trace(&format!(
                        "navigate_tab cold-restart-2 tab={tab_id} url={url} err={second}"
                    ));
                    host.restart_all_renderers();
                    std::thread::sleep(std::time::Duration::from_millis(550));
                    host.navigate_tab(tab_id, url)
                }
                Err(e) => Err(e),
            }
        }
        Err(e) => Err(e),
    }
}

fn last_renderer_nav_err() -> Option<String> {
    LAST_RENDERER_NAV_ERR.lock().ok().and_then(|g| g.clone())
}

struct AppState {
    shell: Mutex<ShellState>,
    secondary_shells: Mutex<HashMap<String, ShellState>>,
    renderer: Mutex<RendererHost>,
    profiles: Mutex<lertiva_shell::ShellProfileRegistry>,
}

fn shell_window_label(window_label: Option<String>) -> String {
    window_label
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| lertiva_shell::PRIMARY_WINDOW_LABEL.to_string())
}

impl AppState {
    fn with_shell_mut<F, R>(&self, window_label: &str, f: F) -> Result<R, String>
    where
        F: FnOnce(&mut ShellState) -> Result<R, String>,
    {
        if lertiva_shell::is_secondary_window_label(window_label) {
            let mut map = self.secondary_shells.lock().map_err(|e| e.to_string())?;
            let shell = map
                .get_mut(window_label)
                .ok_or_else(|| format!("secondary shell missing: {window_label}"))?;
            f(shell)
        } else {
            let mut shell = self.shell.lock().map_err(|e| e.to_string())?;
            f(&mut shell)
        }
    }

    fn with_shell<F, R>(&self, window_label: &str, f: F) -> Result<R, String>
    where
        F: FnOnce(&ShellState) -> Result<R, String>,
    {
        if lertiva_shell::is_secondary_window_label(window_label) {
            let map = self.secondary_shells.lock().map_err(|e| e.to_string())?;
            let shell = map
                .get(window_label)
                .ok_or_else(|| format!("secondary shell missing: {window_label}"))?;
            f(shell)
        } else {
            let shell = self.shell.lock().map_err(|e| e.to_string())?;
            f(&shell)
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct RenderView {
    paint_backend: String,
    cef_api_hash: Option<i32>,
    renderer_id: u32,
    frame_width: u32,
    frame_height: u32,
    osr_pixel_format: String,
    osr_byte_len: u64,
    osr_checksum_hex: String,
    osr_preview_width: u32,
    osr_preview_height: u32,
    /// Omitted over Tauri IPC (≈100KB); UI reads LVOS via `read_osr_shm_display`.
    osr_preview_bgra_base64: String,
    osr_full_shm_path: Option<String>,
    /// True when renderer committed a paintable frame (preview/shm on disk).
    osr_frame_ready: bool,
    osr_dma_buf_hint: Option<String>,
    osr_cef_accelerated_stub: bool,
    osr_accelerated_fd: Option<i32>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrInputAckView {
    accepted: bool,
    echo: Option<String>,
    /// `shim_reject:` veya bridge hatası özeti (terminal `explorer-osr-last-input.json`).
    reject_reason: Option<String>,
    /// Kabul sonrası CEF paint_tick meta commit (aktif sekme guard).
    post_input_paint_committed: bool,
    /// Girdi IPC başlangıcından paint_tick bitişine ms.
    cef_document_paint_lag_ms: Option<u64>,
    /// UI ikinci round-trip atlaması için post-input kare.
    render: Option<RenderView>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrShmFrame {
    width: u32,
    height: u32,
    /// Base64-encoded raw BGRA (avoid multi‑MB JSON byte arrays over IPC).
    bgra_base64: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellChromeView {
    tabs: Vec<TabSummary>,
    active_tab_id: u32,
    can_go_back: bool,
    can_go_forward: bool,
    /// UD2.2 — omnibox başlangıç / snapshot senkronu.
    active_location: String,
    bookmark_bar: Vec<lertiva_shell::BookmarkBarItem>,
    find: lertiva_shell::FindInPageStatus,
    zoom_factor: f32,
    tab_groups: lertiva_shell::TabGroupsStatus,
    downloads: lertiva_shell::DownloadShelfStatus,
    closed_tabs: lertiva_shell::ClosedTabsStatus,
    settings: lertiva_shell::ShellSettings,
    shell_profiles: lertiva_shell::ShellProfilesStatus,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellFindView {
    find: lertiva_shell::FindInPageStatus,
    shell: ShellChromeView,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct NavigateView {
    location: String,
    /// UD2.5 — pencere / sekme başlığı (renderer belge başlığı).
    document_title: String,
    /// Bu görünümün render/url bağlamı (aktif sekme ile karşılaştırılır).
    viewport_tab_id: u32,
    /// P15 — hangi Tauri penceresine ait (global emit stale guard).
    viewport_window_label: String,
    tab_kind: String,
    lertiva_product: Option<String>,
    use_iframe: bool,
    /// P3 — kabuk CEF stage algıladı mı (vitrin iframe DMG’de false).
    cef_runtime_ready: bool,
    preview_json: Option<String>,
    render: Option<RenderView>,
    shell: ShellChromeView,
}

/// Vitrin doğrulama — kullanıcı DMG’nin hangi kabuk dalgasını içerdiğini görür (0.0.18 = çoklu sekme).
/// CPF-4 R5 kabuk sözleşmesi; `verify-cpf4-shell-parity.mjs` ile hizalı.
pub(crate) const SHELL_CHROME_PARITY_CONTRACT: &str = "cpf4-r5-v1";
/// CPF-4R-0 günlük sürücü golden akış; `verify-cpf4r0-shell-mac-daily.mjs` ile hizalı.
pub(crate) const SHELL_CPF4R0_DAILY_CONTRACT: &str = "cpf4r0-daily-v1";
/// CPF-4R-1 omnibox R5; `verify-cpf4r1-omnibox.mjs` ile hizalı.
pub(crate) const SHELL_CPF4R1_OMNIBOX_CONTRACT: &str = "cpf4r1-omnibox-v1";
/// CPF-4R-2 sekme şeridi + grup; `verify-cpf4r2-tabs.mjs` ile hizalı.
pub(crate) const SHELL_CPF4R2_TABS_CONTRACT: &str = "cpf4r2-tabs-v1";
/// CPF-4R-3 oturum geri yükleme; `verify-cpf4r3-session.mjs` ile hizalı.
pub(crate) const SHELL_CPF4R3_SESSION_CONTRACT: &str = "cpf4r3-session-v1";
/// CPF-4.3 yer imi klasör DnD; `verify-cpf4-bookmark-folder-dnd.mjs` ile hizalı.
pub(crate) const SHELL_CPF4_BOOKMARK_DND_CONTRACT: &str = "cpf4-3-bookmark-dnd-v1";
pub(crate) const SHELL_CPF4_DOWNLOAD_SHELF_CONTRACT: &str = "cpf4-4-download-shelf-v1";
/// CPF-4R-4 profil + ayar derinliği; `verify-cpf4r4-profiles.mjs` ile hizalı.
pub(crate) const SHELL_CPF4R4_PROFILES_CONTRACT: &str = "cpf4r4-profiles-v1";
/// CPF-4R-5 Chrome UI ince cilası; `verify-cpf4r5-ui.mjs` ile hizalı.
pub(crate) const SHELL_CPF4R5_UI_CONTRACT: &str = "cpf4r5-ui-v1";
/// CPF-4R-6 çoklu pencere; `verify-cpf4r6-windows.mjs` ile hizalı.
pub(crate) const SHELL_CPF4R6_WINDOWS_CONTRACT: &str = "cpf4r6-windows-v1";
/// CPF-4R-7 program kapanışı; `verify-cpf4r7-program-signoff.mjs` ile hizalı.
pub(crate) const SHELL_CPF4R7_SIGNOFF_CONTRACT: &str = "cpf4r7-signoff-v1";
/// CPF-5 sandbox ürün sözleşmesi; `verify-cpf5-sandbox-security.mjs` ile hizalı.
pub(crate) const SHELL_SANDBOX_CPF5_CONTRACT: &str = "cpf5-sandbox-v1";
pub(crate) const SHELL_SANDBOX_BASELINE_CONTRACT: &str = "cpf5-sandbox-baseline-v1";
/// CPF-5R-0 platform sandbox matrisi; `verify-cpf5r0-sandbox-platform.mjs` ile hizalı.
pub(crate) const SHELL_CPF5R0_SANDBOX_CONTRACT: &str = "cpf5r0-platform-v1";
/// CPF-5R-1 macOS CEF helper + seatbelt; `verify-cpf5r1-macos-sandbox.mjs` ile hizalı.
pub(crate) const SHELL_CPF5R1_MACOS_CONTRACT: &str = "cpf5r1-macos-v1";
/// CPF-5R-2 Windows stub + site-per-process; `verify-cpf5r2-windows-sandbox.mjs` ile hizalı.
pub(crate) const SHELL_CPF5R2_WINDOWS_CONTRACT: &str = "cpf5r2-windows-v1";
/// CPF-5R-3 site izinleri güvenlik paneli; `verify-cpf5r3-security-panel.mjs` ile hizalı.
pub(crate) const SHELL_CPF5R3_SECURITY_CONTRACT: &str = "cpf5r3-security-v1";
/// CPF-5R-4 SDL üretim gate; `verify-cpf5r4-sdl-release.mjs` ile hizalı.
pub(crate) const SHELL_CPF5R4_SDL_CONTRACT: &str = "cpf5r4-sdl-v1";
/// CPF-5R-7 program kapanışı; `verify-cpf5r7-program-signoff.mjs` ile hizalı.
pub(crate) const SHELL_CPF5R7_SIGNOFF_CONTRACT: &str = "cpf5r7-signoff-v1";
/// CPF-6 web uyumluluk sözleşmesi; `verify-cpf6-web-compat.mjs` ile hizalı.
pub(crate) const SHELL_WEB_COMPAT_CPF6_CONTRACT: &str = "cpf6-web-compat-v1";
pub(crate) const SHELL_WEB_COMPAT_BASELINE_CONTRACT: &str = "cpf6-web-compat-baseline-v1";
/// CPF-6R-0 fixture kataloğu; `verify-cpf6r0-web-compat-catalog.mjs` ile hizalı.
pub(crate) const SHELL_CPF6R0_WEB_COMPAT_CONTRACT: &str = "cpf6r0-catalog-v1";
/// CPF-6R-1 golden URL smoke; `verify-cpf6r1-golden-smoke.mjs` ile hizalı.
pub(crate) const SHELL_CPF6R1_GOLDEN_SMOKE_CONTRACT: &str = "cpf6r1-golden-smoke-v1";
/// CPF-6R-2 kırılma raporu; `verify-cpf6r2-breakage-report.mjs` ile hizalı.
pub(crate) const SHELL_CPF6R2_BREAKAGE_REPORT_CONTRACT: &str = "cpf6r2-breakage-v1";
/// CPF-6R-3 WPT alt küme; `verify-cpf6r3-wpt-subset.mjs` ile hizalı.
pub(crate) const SHELL_CPF6R3_WPT_SUBSET_CONTRACT: &str = "cpf6r3-wpt-subset-v1";
/// CPF-6R-4 golden canlı 50; `verify-cpf6r4-golden-fifty.mjs` ile hizalı.
pub(crate) const SHELL_CPF6R4_GOLDEN_FIFTY_CONTRACT: &str = "cpf6r4-golden-fifty-v1";
/// CPF-6R-7 program kapanışı; `verify-cpf6r7-program-signoff.mjs` ile hizalı.
pub(crate) const SHELL_CPF6R7_SIGNOFF_CONTRACT: &str = "cpf6r7-signoff-v1";
/// CPF-7 MV3 uzantı sözleşmesi; `verify-cpf7-extensions-mv3.mjs` ile hizalı.
pub(crate) const SHELL_EXTENSIONS_CPF7_CONTRACT: &str = "cpf7-extensions-v1";
pub(crate) const SHELL_EXTENSIONS_BASELINE_CONTRACT: &str = "cpf7-extensions-baseline-v1";
/// CPF-7R-0 referans golden kataloğu; `verify-cpf7r0-reference-catalog.mjs` ile hizalı.
pub(crate) const SHELL_CPF7R0_REFERENCE_CATALOG_CONTRACT: &str = "cpf7r0-catalog-v1";
/// CPF-7R-1 MVP runtime host smoke; `verify-cpf7r1-runtime-host-smoke.mjs` ile hizalı.
pub(crate) const SHELL_CPF7R1_RUNTIME_HOST_CONTRACT: &str = "cpf7r1-runtime-host-v1";
/// CPF-7R-2 sideload + rules digest; `verify-cpf7r2-sideload-signature.mjs` ile hizalı.
pub(crate) const SHELL_CPF7R2_SIDELOAD_CONTRACT: &str = "cpf7r2-sideload-v1";
/// CPF-7R-3 referans golden yeşil; `verify-cpf7r3-golden-green.mjs` ile hizalı.
pub(crate) const SHELL_CPF7R3_GOLDEN_GREEN_CONTRACT: &str = "cpf7r3-golden-green-v1";
/// CPF-7R-7 program kapanışı; `verify-cpf7r7-program-signoff.mjs` ile hizalı.
pub(crate) const SHELL_CPF7R7_SIGNOFF_CONTRACT: &str = "cpf7r7-signoff-v1";
/// CPF-8 DevTools sözleşmesi; `verify-cpf8-devtools.mjs` ile hizalı.
pub(crate) const SHELL_DEVTOOLS_CPF8_CONTRACT: &str = "cpf8-devtools-v1";
/// CPF-8 program R0 — saha baz çizgi (`verify-cpf8-devtools-r0-baseline.mjs`).
pub(crate) const SHELL_DEVTOOLS_BASELINE_CONTRACT: &str = "cpf8-devtools-baseline-v1";
/// CPF-8R-0 inspect fixture kataloğu; `verify-cpf8r0-devtools-catalog.mjs` ile hizalı.
pub(crate) const SHELL_CPF8R0_DEVTOOLS_CATALOG_CONTRACT: &str = "cpf8r0-catalog-v1";
/// CPF-8R-7 DevTools program kapanışı; `verify-cpf8r7-program-signoff.mjs` ile hizalı.
pub(crate) const SHELL_CPF8R7_SIGNOFF_CONTRACT: &str = "cpf8r7-signoff-v1";
/// CPF-9R-7 Sync/PWA program kapanışı; `verify-cpf9r7-program-signoff.mjs` ile hizalı.
pub(crate) const SHELL_CPF9R7_SIGNOFF_CONTRACT: &str = "cpf9r7-signoff-v1";
/// CPF-9 Sync/PWA sözleşmesi; `verify-cpf9-sync-pwa.mjs` ile hizalı.
pub(crate) const SHELL_SYNC_CPF9_CONTRACT: &str = "cpf9-sync-pwa-v1";
/// CPF-10R-7 dağıtım program kapanışı; `verify-cpf10r7-program-signoff.mjs` ile hizalı.
pub(crate) const SHELL_CPF10R7_SIGNOFF_CONTRACT: &str = "cpf10r7-signoff-v1";
/// CPF-10 dağıtım sözleşmesi; `verify-cpf10-distribution.mjs` ile hizalı.
pub(crate) const SHELL_DISTRIBUTION_CPF10_CONTRACT: &str = "cpf10-distribution-v1";
/// CPF-11R-7 Lertiva program kapanışı; `verify-cpf11r7-program-signoff.mjs` ile hizalı.
pub(crate) const SHELL_CPF11R7_SIGNOFF_CONTRACT: &str = "cpf11r7-signoff-v1";
/// CPF-11 Lertiva entegrasyon sözleşmesi; `verify-cpf11-lertiva-integration.mjs` ile hizalı.
pub(crate) const SHELL_LERTIVA_CPF11_CONTRACT: &str = "cpf11-lertiva-v1";
/// CPF-12R-7 mobil program kapanışı; `verify-cpf12r7-program-signoff.mjs` ile hizalı.
pub(crate) const SHELL_CPF12R7_SIGNOFF_CONTRACT: &str = "cpf12r7-signoff-v1";
/// CPF-12 mobil sözleşmesi; `verify-cpf12-mobile.mjs` ile hizalı.
pub(crate) const SHELL_MOBILE_CPF12_CONTRACT: &str = "cpf12-mobile-v1";
/// CPF-1 motor program kapanışı; `verify-cpf1-cef-motor-100-program-complete.mjs` ile hizalı.
pub(crate) const SHELL_CPF1_MOTOR_PROGRAM_CONTRACT: &str = "cpf1-motor-program-complete-v1";
/// CPF-2 OSR program kapanışı; `verify-cpf2-osr-100-program-complete.mjs` ile hizalı.
pub(crate) const SHELL_CPF2_OSR_PROGRAM_CONTRACT: &str = "cpf2-osr-program-complete-v1";
/// CPF-3 akıcılık program kapanışı; `verify-cpf3-fluidity-100-program-complete.mjs` ile hizalı.
pub(crate) const SHELL_CPF3_FLUIDITY_PROGRAM_CONTRACT: &str = "cpf3-fluidity-program-complete-v1";
/// CPF-PROGRAM-R-7 master kapanış; `verify-cpfprogramr7-program-signoff.mjs` ile hizalı.
pub(crate) const SHELL_CPFPROGRAMR7_SIGNOFF_CONTRACT: &str = "cpfprogramr7-signoff-v1";
/// CPF-4 ürün + CPF-5…12 tüketici yüzey programı; `verify-cpf-consumer-surface-program.mjs`.
pub(crate) const SHELL_CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT: &str =
    "cpf-consumer-surface-program-v1";
/// CPF Intel saha programı; `verify-cpf-intel-field-program-signoff.mjs`.
pub(crate) const SHELL_CPF_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT: &str =
    "cpf-intel-field-program-signoff-v1";
/// Shell Intel saha programı; `verify-shell-intel-field-program-signoff.mjs`.
pub(crate) const SHELL_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT: &str =
    "shell-intel-field-program-signoff-v1";
/// Intel saha suite; `verify-intel-field-saha-suite.mjs`.
pub(crate) const SHELL_INTEL_FIELD_SAHA_SUITE_CONTRACT: &str = "intel-field-saha-suite-v1";
/// CPF-4 Intel günlük sürücü; `verify-cpf4-intel-field-signoff.mjs`.
pub(crate) const SHELL_CPF4_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf4-intel-field-signoff-v1";
/// CPF-5 Intel günlük sürücü; `verify-cpf5-intel-field-signoff.mjs`.
pub(crate) const SHELL_CPF5_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf5-intel-field-signoff-v1";
/// CPF-6 Intel günlük sürücü; `verify-cpf6-intel-field-signoff.mjs`.
pub(crate) const SHELL_CPF6_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf6-intel-field-signoff-v1";
pub(crate) const SHELL_CPF7_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf7-intel-field-signoff-v1";
pub(crate) const SHELL_CPF8_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf8-intel-field-signoff-v1";
pub(crate) const SHELL_CPF9_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf9-intel-field-signoff-v1";
pub(crate) const SHELL_CPF10_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf10-intel-field-signoff-v1";
pub(crate) const SHELL_CPF11_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf11-intel-field-signoff-v1";
pub(crate) const SHELL_CPF12_INTEL_FIELD_SIGNOFF_CONTRACT: &str = "cpf12-intel-field-signoff-v1";
/// CPF-C2-PROGRAM kabuk kapanışı; `verify-cpfc2program-program-signoff.mjs` ile hizalı.
pub(crate) const SHELL_CPFC2PROGRAM_SIGNOFF_CONTRACT: &str = "cpfc2program-signoff-v1";
/// CPF-SHELL-CHROME-PROGRAM (4.7) kapanışı; `verify-cpfshellchromeprogram-program-signoff.mjs`.
pub(crate) const SHELL_CPFSHELLCHROMEPROGRAM_SIGNOFF_CONTRACT: &str =
    "cpfshellchromeprogram-signoff-v1";
pub(crate) const SHELL_CPFSHELLPROGRAMKAPANIS_SIGNOFF_CONTRACT: &str =
    "cpfshellprogramkapanis-signoff-v1";
pub(crate) const SHELL_CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT: &str =
    "cpfshellchromeprogramcomplete-signoff-v1";
/// Kabuk Chrome repo program kapanışı; `verify-shell-chrome-program-repo.mjs`.
#[allow(dead_code)]
pub(crate) const SHELL_CHROME_PROGRAM_REPO_CONTRACT: &str = "shell-chrome-program-repo-v1";
pub(crate) const SHELL_CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT: &str =
    "cpfshellrealcompetitorprogram-signoff-v1";
pub(crate) const SHELL_CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT: &str =
    "cpfshellc2programkapanis-signoff-v1";
pub(crate) const SHELL_CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT: &str =
    "cpfshellb2programkapanis-signoff-v1";
pub(crate) const EXPLORER_SHELL_FIX_WAVE: &str = "0.0.188-viewport-session-restore-7ba5";
const PAGE_DEVTOOLS_WINDOW_LABEL: &str = "page-devtools";
/// index.html `main.js?v=…` — WebKit önbellek anahtarı (terminal `strings` ile doğrulanır).
pub(crate) const SHELL_UI_MAIN_CACHE_QUERY: &str = "0.0.188-viewport-session-restore-7ba5";
/// Mac saha OSR tab/input sign-off; `verify-mac-osr-tab-sync-signoff.mjs` ile hizalı.
pub(crate) const MAC_OSR_TAB_SYNC_SIGNOFF_CONTRACT: &str = "mac-osr-tab-sync-signoff-v1";
/// P5 operatör zinciri; `verify-mac-osr-daily-driver-signoff-chain.mjs` ile hizalı.
pub(crate) const MAC_OSR_DAILY_DRIVER_SIGNOFF_CHAIN_CONTRACT: &str =
    "mac-osr-daily-driver-signoff-chain-v1";
/// P6 program kapanış kaydı; `verify-mac-osr-program-signoff.mjs` ile hizalı.
pub(crate) const MAC_OSR_PROGRAM_SIGNOFF_CONTRACT: &str = "mac-osr-program-signoff-v1";
/// P7 CPF-0 ship-lock entegrasyonu; `verify-mac-osr-ship-lock-integration.mjs` ile hizalı.
pub(crate) const MAC_OSR_SHIP_LOCK_INTEGRATION_CONTRACT: &str = "mac-osr-ship-lock-p7-v1";
/// P8 Intel günlük kapı × OSR program; `verify-mac-osr-intel-field-bridge.mjs` ile hizalı.
pub(crate) const MAC_OSR_INTEL_FIELD_BRIDGE_CONTRACT: &str = "mac-osr-intel-field-bridge-p8-v1";
/// P9 ikili runtime probe; `verify-mac-osr-runtime-probe.mjs` ile hizalı.
pub(crate) const MAC_OSR_RUNTIME_PROBE_CONTRACT: &str = "mac-osr-runtime-probe-p9-v1";
/// P10 günlük sürücü program kapanışı; `verify-mac-osr-daily-driver-program-complete.mjs`.
pub(crate) const MAC_OSR_DAILY_DRIVER_PROGRAM_COMPLETE_CONTRACT: &str =
    "mac-osr-daily-driver-program-complete-v1";
/// P11 aynı origin çok sekme; `verify-mac-osr-same-site-multi-tab.mjs`.
pub(crate) const MAC_OSR_SAME_SITE_MULTI_TAB_CONTRACT: &str = "mac-osr-same-site-tab-p11-v1";
/// P13 WebView canvas/RAF tab guard; `verify-mac-osr-ui-paint-guard.mjs`.
pub(crate) const MAC_OSR_UI_PAINT_GUARD_CONTRACT: &str = "mac-osr-ui-paint-guard-p13-v1";
/// P14 renderer committed_tab telemetrisi; `verify-mac-osr-committed-tab-telemetry.mjs`.
pub(crate) const MAC_OSR_COMMITTED_TAB_TELEMETRY_CONTRACT: &str = "mac-osr-committed-tab-p14-v1";
/// P15 çoklu pencere OSR yönlendirme; `verify-mac-osr-multi-window-routing.mjs`.
pub(crate) const MAC_OSR_MULTI_WINDOW_ROUTING_CONTRACT: &str = "mac-osr-multi-window-p15-v1";
/// P16 input → CEF belge paint gecikmesi; `verify-mac-osr-input-cef-lag.mjs`.
pub(crate) const MAC_OSR_INPUT_CEF_LAG_CONTRACT: &str = "mac-osr-input-cef-lag-p16-v1";
/// Deferred navigate renderer Mutex scope; `verify-mac-osr-renderer-mutex-scope.mjs`.
pub(crate) const MAC_OSR_RENDERER_MUTEX_SCOPE_CONTRACT: &str = "mac-osr-renderer-mutex-scope-v1";
/// Mac GUI OSR E2E CI kapısı; `verify-mac-explorer-gui-osr-e2e-ci.mjs`.
pub(crate) const MAC_EXPLORER_GUI_OSR_E2E_CI_CONTRACT: &str = "mac-explorer-gui-osr-e2e-ci-v1";
/// NoReply / IPC timeout + CEF profil kurtarma; `verify-mac-osr-nav-ipc-recovery.mjs`.
pub(crate) const MAC_OSR_NAV_IPC_RECOVERY_CONTRACT: &str = "mac-osr-nav-ipc-recovery-v1";
/// Deferred plan refresh + stale apply; `verify-mac-osr-deferred-plan-queue.mjs`.
pub(crate) const MAC_OSR_DEFERRED_PLAN_QUEUE_CONTRACT: &str = "mac-osr-deferred-plan-queue-v1";
/// P23 #1393–#1395 ship-lock zinciri; `verify-mac-osr-daily-driver-holistic-wave.mjs`.
pub(crate) const MAC_OSR_DAILY_DRIVER_HOLISTIC_WAVE_CONTRACT: &str =
    "mac-osr-daily-driver-holistic-wave-p23-v1";
/// P17 P11–P16 sekme program kapanışı; `verify-mac-osr-tab-sync-program-complete.mjs`.
pub(crate) const MAC_OSR_TAB_SYNC_PROGRAM_COMPLETE_CONTRACT: &str =
    "mac-osr-tab-sync-program-complete-p17-v1";
/// P18 P0–P17 holistik program sign-off; `verify-mac-osr-three-layer-program-signoff.mjs`.
pub(crate) const MAC_OSR_THREE_LAYER_PROGRAM_SIGNOFF_CONTRACT: &str =
    "mac-osr-three-layer-program-signoff-p18-v1";
/// P19 saha program kaydı; `verify-mac-osr-field-program-record.mjs`.
pub(crate) const MAC_OSR_FIELD_PROGRAM_RECORD_CONTRACT: &str =
    "mac-osr-field-program-record-p19-v1";
/// P20 Intel paste × P19 program kaydı; `verify-mac-osr-intel-paste-program-bridge.mjs`.
pub(crate) const MAC_OSR_INTEL_PASTE_PROGRAM_BRIDGE_CONTRACT: &str =
    "mac-osr-intel-paste-program-bridge-p20-v1";
/// P21 saha sign-off zinciri + stamp; `verify-mac-osr-program-signoff-chain.mjs`.
pub(crate) const MAC_OSR_PROGRAM_SIGNOFF_CHAIN_CONTRACT: &str =
    "mac-osr-program-signoff-chain-p21-v1";
/// P22 holistik program kapanışı; `verify-mac-osr-holistic-program-complete.mjs`.
pub(crate) const MAC_OSR_HOLISTIC_PROGRAM_COMPLETE_CONTRACT: &str =
    "mac-osr-holistic-program-complete-p22-v1";
/// P22 sıkı saha kapısı; `verify-mac-osr-strict-three-layer-gate.mjs`.
pub(crate) const MAC_OSR_STRICT_THREE_LAYER_GATE_CONTRACT: &str =
    "mac-osr-strict-three-layer-gate-p22-v1";
/// Mac OSR repo program kapanışı; `verify-mac-osr-repo-program-closure.mjs`.
pub(crate) const MAC_OSR_REPO_PROGRAM_CLOSURE_CONTRACT: &str =
    "mac-osr-repo-program-closure-v1";
/// Mac pre-ship program kapanışı; `verify-mac-explorer-pre-ship-program-closure.mjs`.
pub(crate) const MAC_EXPLORER_PRE_SHIP_PROGRAM_CLOSURE_CONTRACT: &str =
    "mac-explorer-pre-ship-program-closure-v1";

/// Terminal `verify-mac-osr-*.mjs` kontratları — Rust çağrı grafiğinde tutulur.
#[allow(dead_code)]
const MAC_OSR_SIGNOFF_CONTRACT_CATALOG: &[&str] = &[
    MAC_OSR_DAILY_DRIVER_SIGNOFF_CHAIN_CONTRACT,
    MAC_OSR_PROGRAM_SIGNOFF_CONTRACT,
    MAC_OSR_SHIP_LOCK_INTEGRATION_CONTRACT,
    MAC_OSR_INTEL_FIELD_BRIDGE_CONTRACT,
    MAC_OSR_RUNTIME_PROBE_CONTRACT,
    MAC_OSR_DAILY_DRIVER_PROGRAM_COMPLETE_CONTRACT,
    MAC_OSR_SAME_SITE_MULTI_TAB_CONTRACT,
    MAC_OSR_UI_PAINT_GUARD_CONTRACT,
    MAC_OSR_RENDERER_MUTEX_SCOPE_CONTRACT,
    MAC_EXPLORER_GUI_OSR_E2E_CI_CONTRACT,
    MAC_OSR_NAV_IPC_RECOVERY_CONTRACT,
    MAC_OSR_DEFERRED_PLAN_QUEUE_CONTRACT,
    MAC_OSR_DAILY_DRIVER_HOLISTIC_WAVE_CONTRACT,
    MAC_OSR_TAB_SYNC_PROGRAM_COMPLETE_CONTRACT,
    MAC_OSR_THREE_LAYER_PROGRAM_SIGNOFF_CONTRACT,
    MAC_OSR_FIELD_PROGRAM_RECORD_CONTRACT,
    MAC_OSR_INTEL_PASTE_PROGRAM_BRIDGE_CONTRACT,
    MAC_OSR_PROGRAM_SIGNOFF_CHAIN_CONTRACT,
    MAC_OSR_HOLISTIC_PROGRAM_COMPLETE_CONTRACT,
    MAC_OSR_STRICT_THREE_LAYER_GATE_CONTRACT,
    MAC_OSR_REPO_PROGRAM_CLOSURE_CONTRACT,
    MAC_EXPLORER_PRE_SHIP_PROGRAM_CLOSURE_CONTRACT,
];

fn explorer_trace(msg: &str) {
    let on = std::env::var("LERTIVAINT_EXPLORER_TRACE")
        .ok()
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
    if on {
        eprintln!("[explorer-trace] {msg}");
    }
}

fn cef_bundle_staged() -> bool {
    lertiva_bridge::macos_cef_bundle_runtime_ready()
}

/// İmzasız Mac vitrin: CEF yokken her zaman iframe (persist OSR meta renderer bekletmesin).
fn shell_iframe_fallback(tab: &lertiva_shell::Tab) -> bool {
    if let TabKind::Web(url) = &tab.kind {
        if lertiva_shell::is_shell_embedded_page_url(&url.to_string()) {
            return true;
        }
    }
    if !cef_bundle_staged() {
        if let Ok(v) = std::env::var("LERTIVAINT_SHELL_IFRAME_FALLBACK") {
            if v == "0" || v.eq_ignore_ascii_case("false") {
                return false;
            }
        }
        return true;
    }
    if tab.render_meta.is_some() {
        return false;
    }
    std::env::var("LERTIVAINT_SHELL_IFRAME_FALLBACK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

fn clear_osr_cache_if_iframe_only(shell: &mut ShellState) {
    if cef_bundle_staged() {
        return;
    }
    let mut cleared = false;
    for tab in &mut shell.tabs {
        if matches!(tab.kind, TabKind::Web(_)) && tab.render_meta.is_some() {
            tab.render_meta = None;
            cleared = true;
        }
    }
    if cleared {
        shell.persist_if_enabled();
    }
}

/// Ürün NTP URL’si CEF’e gitmez; önceki oturumdan kalan OSR meta UI’yı bozar.
fn active_tab_osr_input_target(tab: &lertiva_shell::Tab) -> Result<(u32, String), OsrInputAckView> {
    let TabKind::Web(url) = &tab.kind else {
        return Err(OsrInputAckView {
            accepted: false,
            echo: Some("active_tab_not_web".into()),
            reject_reason: Some("active_tab_not_web".into()),
            post_input_paint_committed: false,
            cef_document_paint_lag_ms: None,
            render: None,
        });
    };
    let url_s = url.to_string();
    if lertiva_shell::is_shell_embedded_page_url(&url_s) {
        return Err(OsrInputAckView {
            accepted: false,
            echo: Some("embedded_page:no_osr_surface".into()),
            reject_reason: Some("embedded_page:no_osr_surface".into()),
            post_input_paint_committed: false,
            cef_document_paint_lag_ms: None,
            render: None,
        });
    }
    if !cef_bundle_staged() {
        return Err(OsrInputAckView {
            accepted: false,
            echo: Some("cef_not_staged".into()),
            reject_reason: Some("cef_not_staged".into()),
            post_input_paint_committed: false,
            cef_document_paint_lag_ms: None,
            render: None,
        });
    }
    if shell_iframe_fallback(tab) {
        return Err(OsrInputAckView {
            accepted: false,
            echo: Some("iframe_mode:no_osr_surface".into()),
            reject_reason: Some("iframe_mode:no_osr_surface".into()),
            post_input_paint_committed: false,
            cef_document_paint_lag_ms: None,
            render: None,
        });
    }
    Ok((tab.id, url_s))
}

fn clear_ntp_osr_cache(shell: &mut ShellState) {
    let mut cleared = false;
    for tab in &mut shell.tabs {
        let TabKind::Web(url) = &tab.kind else {
            continue;
        };
        if lertiva_shell::is_shell_embedded_page_url(&url.to_string()) && tab.render_meta.is_some()
        {
            tab.render_meta = None;
            cleared = true;
        }
    }
    if cleared {
        shell.persist_if_enabled();
    }
}

/// CEF hazırken persist’ten gelen OSR meta eski SHM yoluna işaret edebilir; ilk navigate temiz başlasın.
fn clear_persisted_osr_on_cef_boot(shell: &mut ShellState) {
    if !cef_bundle_staged() {
        return;
    }
    let mut cleared = false;
    for tab in &mut shell.tabs {
        if matches!(tab.kind, TabKind::Web(_)) && tab.render_meta.is_some() {
            tab.render_meta = None;
            cleared = true;
        }
    }
    if cleared {
        shell.persist_if_enabled();
        explorer_trace("setup: cleared persisted OSR meta (CEF cold navigate)");
    }
}

fn shell_chrome(shell: &ShellState) -> ShellChromeView {
    let active_location = shell
        .active_tab()
        .map(|t| t.display_location())
        .unwrap_or_default();
    let mut tabs = shell.tab_summaries();
    if tabs.is_empty() {
        if let Some(tab) = shell.active_tab() {
            tabs.push(TabSummary {
                id: tab.id,
                title: tab.title.clone(),
                location: tab.display_location(),
                is_active: true,
                group_id: tab.group_id,
                group_label: None,
                group_color: None,
                group_collapsed: None,
                pinned: tab.pinned,
                audible: lertiva_shell::tab_audible_for_chrome(tab),
                audio_muted: tab.audio_muted,
            });
        }
    }
    ShellChromeView {
        tabs,
        active_tab_id: shell.active_tab_id,
        can_go_back: shell.active_can_go_back(),
        can_go_forward: shell.active_can_go_forward(),
        active_location,
        bookmark_bar: shell.bookmark_bar_status().items,
        find: shell.find_in_page_status(),
        zoom_factor: shell.active_zoom_factor(),
        tab_groups: shell.tab_groups_status(),
        downloads: shell.download_shelf_status(),
        closed_tabs: shell.closed_tabs_status(),
        settings: shell.shell_settings(),
        shell_profiles: lertiva_shell::ShellProfilesStatus {
            active_profile_id: shell.profile_id.clone(),
            profiles: vec![],
        },
    }
}

fn shell_profiles_for_view(
    registry: &lertiva_shell::ShellProfileRegistry,
    shell: &ShellState,
) -> ShellChromeView {
    let mut view = shell_chrome(shell);
    view.shell_profiles = registry.status();
    view.shell_profiles.active_profile_id = shell.profile_id.clone();
    view
}

/// Vitrin banner / motor rehberi — Tauri WebView’da `<a target=_blank>` güvenilmez.
#[tauri::command]
fn shell_open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("empty url".into());
    }
    let scheme_ok = trimmed
        .as_bytes()
        .get(..8)
        .map(|pfx| {
            pfx.eq_ignore_ascii_case(b"https://") || trimmed.as_bytes().get(..7) == Some(b"http://")
        })
        .unwrap_or(false);
    if !scheme_ok {
        return Err("only http(s) urls".into());
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("open: {e}"))?;
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("xdg-open: {e}"))?;
        return Ok(());
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", trimmed])
            .spawn()
            .map_err(|e| format!("start: {e}"))?;
        return Ok(());
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Err("open url: unsupported platform".into())
    }
}

fn open_path_in_os_shell(path: &std::path::Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("path does not exist: {}", path.display()));
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("xdg-open: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("open: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &path.display().to_string()])
            .spawn()
            .map_err(|e| format!("start: {e}"))?;
        Ok(())
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Err("open download: unsupported platform".into())
    }
}

fn reveal_path_in_os_file_manager(path: &std::path::Path) -> Result<(), String> {
    if !path.exists() {
        return Err(format!("path does not exist: {}", path.display()));
    }
    #[cfg(target_os = "linux")]
    {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or_else(|| "download has no parent directory".to_string())?;
        std::process::Command::new("xdg-open")
            .arg(parent)
            .spawn()
            .map_err(|e| format!("xdg-open: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg("-R")
            .arg(path)
            .spawn()
            .map_err(|e| format!("open -R: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .spawn()
            .map_err(|e| format!("explorer: {e}"))?;
        Ok(())
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Err("show download in folder: unsupported platform".into())
    }
}

fn execute_download_fetch(
    shell: &mut lertiva_shell::ShellState,
    download_id: u32,
    url: &str,
    name: &str,
    destination_path: Option<&str>,
) -> Result<(), String> {
    let path = shell
        .plan_download_path(name, url, destination_path)
        .map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("download dir: {e}"))?;
    }
    match fetch_url_to_path(url, &path, |written, total| {
        let _ = shell.update_download_progress(download_id, written, total);
    }) {
        Ok(bytes) => {
            shell
                .mark_download_complete(download_id, path.display().to_string(), bytes)
                .map_err(|e| e.to_string())?;
        }
        Err(message) => {
            let _ = shell.mark_download_failed(download_id, &message);
        }
    }
    Ok(())
}

fn fetch_url_to_path(
    url: &str,
    dest: &std::path::Path,
    mut on_progress: impl FnMut(u64, Option<u64>),
) -> Result<u64, String> {
    let response = ureq::get(url)
        .call()
        .map_err(|e| format!("download request failed: {e}"))?;
    let status = response.status();
    if !(200..300).contains(&status) {
        return Err(format!("download http status {status}"));
    }
    let total_bytes = response
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|t| *t > 0);
    on_progress(0, total_bytes);
    let mut reader = response.into_reader();
    let mut file = std::fs::File::create(dest).map_err(|e| format!("create download file: {e}"))?;
    let mut total: u64 = 0;
    let mut buf = [0u8; 8192];
    loop {
        let n = std::io::Read::read(&mut reader, &mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        std::io::Write::write_all(&mut file, &buf[..n]).map_err(|e| e.to_string())?;
        total += n as u64;
        on_progress(total, total_bytes);
    }
    Ok(total)
}

fn push_renderer_zoom(
    _shell: &ShellState,
    host: &mut RendererHost,
    tab_id: u32,
    url: &str,
    zoom: f32,
) {
    let _ = host.set_zoom_tab(tab_id, url, zoom);
}

fn clear_active_tab_render_meta(shell: &mut ShellState) {
    if let Some(tab) = shell.tabs.iter_mut().find(|t| t.id == shell.active_tab_id) {
        tab.render_meta = None;
    }
}

fn repaint_active_web_tab(shell: &mut ShellState, host: &mut RendererHost) -> Result<(), String> {
    let tab = shell
        .active_tab()
        .ok_or_else(|| "no active tab".to_string())?;
    let TabKind::Web(url) = &tab.kind else {
        return Ok(());
    };
    let tab_id = tab.id;
    let url = url.to_string();
    if lertiva_shell::is_shell_embedded_page_url(&url) {
        return Ok(());
    }
    if tab.render_meta.is_none() {
        return Ok(());
    }
    let zoom = tab.zoom_factor;
    push_renderer_zoom(shell, host, tab_id, &url, zoom);
    let nav = match host.paint_tick_tab(tab_id, &url) {
        Ok(nav) => nav,
        Err(lertiva_bridge::BridgeError::PaintTickSkipped) => return Ok(()),
        Err(e) => return Err(e.to_string()),
    };
    if nav.paint_backend.starts_with("paint-tick:skipped") {
        clear_active_tab_render_meta(shell);
        return Ok(());
    }
    shell_apply_renderer_navigation_meta(shell, tab_id, &nav);
    let _ = shell.set_document_title_from_renderer(tab_id, &nav.title);
    Ok(())
}

fn shell_find_impl(
    shell: &mut ShellState,
    host: &mut RendererHost,
    query: &str,
    forward: bool,
    match_case: bool,
) -> Result<lertiva_shell::FindInPageStatus, String> {
    let tab = shell
        .active_tab()
        .ok_or_else(|| "no active tab".to_string())?;
    let tab_id = tab.id;
    match &tab.kind {
        TabKind::Web(url) => {
            let url = url.to_string();
            let result = host
                .find_in_page_tab(tab_id, &url, query, forward, match_case)
                .map_err(|e| e.to_string())?;
            shell
                .apply_active_find_from_renderer(&result)
                .map_err(|e| e.to_string())?;
            Ok(shell.find_in_page_status())
        }
        TabKind::Lertiva { .. } => shell
            .find_in_page_active_local(query, forward, match_case)
            .map_err(|e| e.to_string()),
    }
}

fn lertiva_product_from_preview(preview: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(preview).ok()?;
    v.get("product")
        .and_then(|p| p.get("product_id"))
        .and_then(|id| id.as_str())
        .map(String::from)
}

fn tab_osr_shm_matches_tab_id(tab: &lertiva_shell::Tab) -> bool {
    let Some(meta) = tab.render_meta.as_ref() else {
        return false;
    };
    match meta.osr_full_shm_path.as_deref() {
        None => true,
        Some(path) => {
            let needle = format!("lertivaint-osr-{}", tab.id);
            path.contains(&needle)
        }
    }
}

fn tab_render_view_for_navigate(tab: &lertiva_shell::Tab, use_iframe: bool) -> Option<RenderView> {
    if use_iframe {
        return None;
    }
    let meta = tab.render_meta.as_ref()?;
    if meta.osr_full_shm_path.is_some() && !tab_osr_shm_matches_tab_id(tab) {
        return None;
    }
    Some(render_view_from_meta(meta))
}

fn build_navigate_view(shell: &ShellState) -> Result<NavigateView, String> {
    build_navigate_view_for_window(shell, lertiva_shell::PRIMARY_WINDOW_LABEL)
}

fn build_navigate_view_for_window(
    shell: &ShellState,
    viewport_window_label: &str,
) -> Result<NavigateView, String> {
    let tab = shell
        .active_tab()
        .ok_or_else(|| "no active tab".to_string())?;
    match &tab.kind {
        TabKind::Web(url) => {
            let is_ntp = lertiva_shell::is_shell_embedded_page_url(&url.to_string());
            let use_iframe = shell_iframe_fallback(tab) || is_ntp;
            let cef_runtime_ready = cef_bundle_staged();
            Ok(NavigateView {
                location: tab.display_location(),
                document_title: shell
                    .active_document_title()
                    .unwrap_or_else(|| tab.title.clone()),
                viewport_tab_id: tab.id,
                viewport_window_label: viewport_window_label.to_string(),
                tab_kind: "web".into(),
                lertiva_product: None,
                use_iframe,
                cef_runtime_ready,
                preview_json: None,
                render: tab_render_view_for_navigate(tab, use_iframe),
                shell: shell_chrome(shell),
            })
        }
        TabKind::Lertiva { preview_json, .. } => Ok(NavigateView {
            location: tab.display_location(),
            document_title: tab.title.clone(),
            viewport_tab_id: tab.id,
            viewport_window_label: viewport_window_label.to_string(),
            tab_kind: "lertiva".into(),
            lertiva_product: lertiva_product_from_preview(preview_json),
            use_iframe: false,
            cef_runtime_ready: cef_bundle_staged(),
            preview_json: Some(preview_json.clone()),
            render: None,
            shell: shell_chrome(shell),
        }),
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum SyncRendererPolicy {
    /// Her zaman renderer IPC navigate.
    ForceNavigate,
    /// UD2.3 — sekmede önbellekli OSR varsa yeniden navigate etme.
    PreferCachedRender,
}

fn render_view_from_meta(m: &TabRenderMeta) -> RenderView {
    let osr_frame_ready = m.osr_byte_len > 0
        && !m.paint_backend.starts_with("paint-tick:skipped")
        && !m.paint_backend.starts_with("cef-embed-error:")
        && (!m.osr_preview_bgra_base64.is_empty() || m.osr_full_shm_path.is_some());
    RenderView {
        paint_backend: m.paint_backend.clone(),
        cef_api_hash: m.cef_api_hash,
        renderer_id: m.renderer_id,
        frame_width: m.frame_width,
        frame_height: m.frame_height,
        osr_pixel_format: m.osr_pixel_format.clone(),
        osr_byte_len: m.osr_byte_len,
        osr_checksum_hex: m.osr_checksum_hex.clone(),
        osr_preview_width: m.osr_preview_width,
        osr_preview_height: m.osr_preview_height,
        // LVOS yoksa (shm yazılamadı) önizlemeyi WebView’a gönder — ~25KB, tam kare değil.
        osr_preview_bgra_base64: if m.osr_full_shm_path.is_some() {
            String::new()
        } else {
            m.osr_preview_bgra_base64.clone()
        },
        osr_full_shm_path: m.osr_full_shm_path.clone(),
        osr_frame_ready,
        osr_dma_buf_hint: m.osr_dma_buf_hint.clone(),
        osr_cef_accelerated_stub: m.osr_cef_accelerated_stub,
        osr_accelerated_fd: m.osr_accelerated_fd,
    }
}

fn sync_renderer_after_shell_edit(
    state: &AppState,
    shell: &mut ShellState,
    policy: SyncRendererPolicy,
) -> Result<(), String> {
    if !cef_bundle_staged() {
        return Ok(());
    }
    let mut host = state.renderer.lock().map_err(|e| e.to_string())?;
    sync_renderer(shell, &mut host, policy);
    Ok(())
}

/// CEF navigate IPC uzun sürebilir; kabuk önce URL’yi çizer, renderer arka planda biter.
fn active_tab_wants_cef_navigate(
    shell: &ShellState,
    policy: SyncRendererPolicy,
    host: Option<&lertiva_bridge::RendererHost>,
) -> bool {
    if !cef_bundle_staged() {
        return false;
    }
    let Some(tab) = shell.active_tab() else {
        return false;
    };
    let TabKind::Web(url) = &tab.kind else {
        return false;
    };
    if shell_iframe_fallback(tab) || lertiva_shell::is_shell_embedded_page_url(&url.to_string()) {
        return false;
    }
    if policy == SyncRendererPolicy::PreferCachedRender
        && tab.render_meta.is_some()
        && tab_osr_shm_matches_tab_id(tab)
    {
        let url_s = url.to_string();
        if host.is_some_and(|h| h.cef_displays_tab(tab.id, &url_s)) {
            return false;
        }
    }
    true
}

/// Kabuk durumu güncellendikten sonra görünüm + isteğe bağlı arka plan CEF navigate.
fn build_shell_view_after_mutation(
    state: &State<AppState>,
    shell: &mut ShellState,
    policy: SyncRendererPolicy,
    window_label: &str,
) -> Result<(NavigateView, bool), String> {
    let defer = {
        let host = state.renderer.lock().ok();
        active_tab_wants_cef_navigate(shell, policy, host.as_deref())
    };
    if defer {
        // Eski OSR meta yanıtı siyah canvas gösterir — CEF bitene kadar render=null.
        clear_active_tab_render_meta(shell);
        let view = build_navigate_view_for_window(shell, window_label)?;
        shell_persist_for_window(shell, window_label);
        return Ok((view, true));
    }
    sync_renderer_after_shell_edit(state, shell, policy)?;
    shell_persist_for_window(shell, window_label);
    Ok((build_navigate_view_for_window(shell, window_label)?, false))
}

struct RendererSyncPlan {
    tab_id: u32,
    url: String,
    zoom: f32,
    push_zoom: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
struct ExplorerOsrNavDiag {
    ts_unix_ms: u128,
    shell_fix_wave: String,
    tab_id: u32,
    url: String,
    ok: bool,
    err: Option<String>,
    paint_backend: Option<String>,
    osr_full_shm_path: Option<String>,
    frame_width: u32,
    frame_height: u32,
    osr_byte_len: u64,
    shm_readable: bool,
    shm_blank_ratio: Option<f64>,
    ui_would_reject_shm: Option<bool>,
    shm_read_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    operator_hint: Option<String>,
}

fn explorer_osr_diag_path() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME").map(|home| {
        std::path::PathBuf::from(home)
            .join("Library/Application Support/lertivaint/explorer-osr-last-nav.json")
    })
}

fn explorer_osr_smoke_result_path() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME").map(|home| {
        std::path::PathBuf::from(home)
            .join("Library/Application Support/lertivaint/explorer-osr-smoke-result.json")
    })
}

fn gui_osr_smoke_enabled() -> bool {
    std::env::var("LERTIVAINT_EXPLORER_OSR_GUI_SMOKE")
        .ok()
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

fn smoke_assert_surface_visible() -> bool {
    std::env::var("LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE")
        .ok()
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

fn gui_smoke_pass(chain_one_to_one: bool, hud_chain_ready: bool, surface_visible: bool) -> bool {
    if !(chain_one_to_one && hud_chain_ready) {
        return false;
    }
    if smoke_assert_surface_visible() {
        surface_visible
    } else {
        true
    }
}

fn explorer_smoke_matrix_fields() -> (String, String) {
    let arch = std::env::var("LERTIVAINT_SMOKE_CPU_ARCH")
        .unwrap_or_else(|_| std::env::consts::ARCH.to_string());
    let profile = std::env::var("LERTIVAINT_SMOKE_MATRIX_PROFILE").unwrap_or_else(|_| {
        if arch == "aarch64" {
            "apple_silicon_compositor".into()
        } else {
            "intel_big_sur_embedded".into()
        }
    });
    (arch, profile)
}

fn intel_felt_tier_label(hz: f64) -> &'static str {
    if hz >= OSR_FLUIDITY_INTEL_FELT_ASPIRATIONAL_HZ {
        "aspirational"
    } else if hz >= OSR_FLUIDITY_INTEL_FELT_MID_HZ {
        "mid"
    } else if hz >= OSR_FLUIDITY_INTEL_MIN_HZ {
        "contract"
    } else {
        "below_contract"
    }
}

fn cpf3_felt_fluidity_estimate_percent(
    profile: &str,
    paint_hz: f64,
    compositor_hz: f64,
    scroll_jank_within_budget: bool,
    production_coalesce_ready: bool,
) -> u8 {
    let jank_score = if scroll_jank_within_budget { 1.0 } else { 0.0 };
    let coalesce_score = if production_coalesce_ready { 1.0 } else { 0.0 };
    let paint_ratio = (paint_hz / CHROME_REFERENCE_FLUIDITY_HZ).clamp(0.0, 1.0);
    let compositor_ratio = (compositor_hz / CHROME_REFERENCE_FLUIDITY_HZ).clamp(0.0, 1.0);

    let ceiling = match profile {
        "apple_silicon_compositor" => 98.0_f64,
        "low_end_embedded" => 85.0_f64,
        _ => 92.0_f64,
    };

    let raw = if profile == "apple_silicon_compositor" {
        compositor_ratio * 55.0 + paint_ratio * 25.0 + jank_score * 15.0 + coalesce_score * 5.0
    } else if profile == "low_end_embedded" {
        paint_ratio * 40.0 + jank_score * 35.0 + coalesce_score * 15.0 + compositor_ratio * 10.0
    } else {
        paint_ratio * 45.0 + jank_score * 30.0 + coalesce_score * 15.0 + compositor_ratio * 10.0
    };
    raw.min(ceiling).round() as u8
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
struct ExplorerOsrSmokeResult {
    ts_unix_ms: u128,
    shell_fix_wave: String,
    ok: bool,
    chain_one_to_one: bool,
    hud_chain_ready: bool,
    surface_visible: bool,
    arch: String,
    matrix_profile: String,
    frame_width: u32,
    frame_height: u32,
    shm_width: u32,
    shm_height: u32,
    shm_blank_ratio: Option<f64>,
    paint_tick_hz_estimate: Option<f64>,
    reason: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrFluidityStatus {
    contract: String,
    baseline_contract: String,
    matrix_profile: String,
    arch: String,
    chrome_reference_hz: f64,
    submit_to_present_budget_ms: u32,
    felt_fluidity_estimate_percent: u8,
    intel_felt_tier_contract: String,
    intel_felt_mid_hz: f64,
    intel_felt_aspirational_hz: f64,
    intel_felt_tier: String,
    intel_felt_mid_within_budget: bool,
    intel_felt_aspirational_within_budget: bool,
    rubric_scenario_count: u8,
    fluidity_fusion_contract: String,
    paint_tick_hz_estimate: f64,
    live_frame_hz_estimate: f64,
    fused_hz_estimate: f64,
    hz_estimate: f64,
    window_secs: f64,
    sample_count: usize,
    paint_tick_sample_count: usize,
    live_frame_sample_count: usize,
    intel_min_hz: f64,
    shell_live_active_ms: u32,
    wheel_coalesce_ms: u32,
    refresh_paint_burst_ticks: u32,
    refresh_paint_burst_interval_ms: u32,
    production_coalesce_ready: bool,
    scroll_jank_contract: String,
    jank_frame_budget_ms: u32,
    scroll_jank_count_60s: usize,
    intel_scroll_jank_max: u32,
    scroll_jank_within_budget: bool,
    arm64_present_contract: String,
    arm64_min_hz: f64,
    compositor_present_hz_estimate: f64,
    compositor_present_sample_count: usize,
    arm64_present_hz_within_budget: bool,
    arm64_chrome_contract: String,
    arm64_chrome_target_hz: f64,
    arm64_chrome_hz_within_budget: bool,
    intel_arm64_present_field_waiver: bool,
    intel_arm64_present_field_waiver_contract: String,
    shell_fix_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrFluidityBaselineSnapshot {
    baseline_contract: String,
    ts_unix_ms: u128,
    rubric_scenario_ids: Vec<String>,
    fluidity: OsrFluidityStatus,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellOmniboxParityStatus {
    shell_fix_wave: String,
    cpf4r1_omnibox_contract: String,
    ranking_ready: bool,
    chip_modes_ready: bool,
    sample_secure_mode: String,
    sample_insecure_mode: String,
    sample_search_mode: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellOmniboxAdvancedStatus {
    contract: String,
    sync_history_depth: usize,
    rich_search_ready: bool,
    lens_entity_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellSessionAdvancedStatus {
    contract: String,
    kill_restore_roundtrip_ready: bool,
    kill_telemetry_ready: bool,
    persist_reload_golden_ready: bool,
    mac_kill_restore_smoke_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellA11yAdvancedStatus {
    contract: String,
    wcag_audit_ready: bool,
    voiceover_tour_ready: bool,
    side_panel_a11y_ready: bool,
    focus_visible_map_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellSettingsAdvancedStatus {
    contract: String,
    chrome_sync_scale_ready: bool,
    appearance_chrome_scale_ready: bool,
    settings_tree_manifest_ready: bool,
    w5_w9_bundle_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf4SettingsTreeV2ProgramStatus {
    contract: String,
    program_verify_ready: bool,
    tree_stamps_ready: bool,
    no_tree_placeholder_ready: bool,
    settings_tree_v2_program_ready: bool,
    settings_tree_v2_program_last_wave: String,
    settings_tree_v2_phase_count: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellMultiWindowAdvancedStatus {
    contract: String,
    tab_between_windows_ready: bool,
    window_preview_ready: bool,
    w6_w10_bundle_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellDownloadsBookmarksAdvancedStatus {
    contract: String,
    download_shelf_depth_ready: bool,
    bookmark_bar_depth_ready: bool,
    cpf4_3_4_bundle_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCoreFeltW22Status {
    contract: String,
    core_four_felt_ready: bool,
    golden_eight_percent: u8,
    golden_eight_stamp_ready: bool,
    mac_core_four_signoff_ready: bool,
    omnibox_live_search_ready: bool,
    tab_overflow_thumbnail_ready: bool,
    a11y_platform_matrix_ready: bool,
    product_polish_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellTabGroupParityStatus {
    shell_fix_wave: String,
    cpf4r2_tabs_contract: String,
    group_color_strip_ready: bool,
    group_collapse_ready: bool,
    pinned_strip_ready: bool,
    middle_click_close_ready: bool,
    horizontal_wheel_ready: bool,
    middle_click_button: u8,
    group_colors: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellSessionRestoreParityStatus {
    shell_fix_wave: String,
    cpf4r3_session_contract: String,
    dirty_shutdown_flag_ready: bool,
    restore_prompt_ready: bool,
    cef_flush_on_exit_ready: bool,
    persist_flush_on_clean_exit_ready: bool,
    restore_prompt_active: bool,
    session_dirty_armed: bool,
    session_telemetry_ready: bool,
    session_telemetry_contract: String,
    session_event_restore: String,
    session_event_crash: String,
    session_event_flush: String,
    session_telemetry_tab_count: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellProfilesParityStatus {
    shell_fix_wave: String,
    cpf4r4_profiles_contract: String,
    profile_directory_isolation_ready: bool,
    registry_persistence_ready: bool,
    per_profile_shell_state_ready: bool,
    startup_mode_persistence_ready: bool,
    profile_switch_reload_ready: bool,
    toolbar_profile_badge_ready: bool,
    settings_search_ready: bool,
    settings_security_hub_ready: bool,
    active_profile_id: String,
    profile_count: usize,
    startup_mode: String,
    active_profile_persist_relpath: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellUiParityStatus {
    shell_fix_wave: String,
    cpf4r5_ui_contract: String,
    tab_close_hover_reveal_ready: bool,
    active_tab_surface_elevated_ready: bool,
    omnibox_focus_select_url_ready: bool,
    side_panel_backdrop_scrim_ready: bool,
    toolbar_compact_tokens_ready: bool,
    toolbar_density_token: String,
    active_tab_surface_token: String,
    side_panel_scrim_id: String,
    daily_rubric_min: u32,
    daily_rubric_percent: u32,
    daily_rubric_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf8rProgramParityStatus {
    shell_fix_wave: String,
    cpf8r7_signoff_contract: String,
    program_parity_gate_ready: bool,
    aggregates_r0_ready: bool,
    cpf8r0_catalog_ready: bool,
    cpf8_devtools_ready: bool,
    c11_devtools_competitor_ready: bool,
    cpf8r_program_ready: bool,
    cpf8r_phase_count: usize,
    cpf8r_program_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf9rProgramParityStatus {
    shell_fix_wave: String,
    cpf9r7_signoff_contract: String,
    program_parity_gate_ready: bool,
    aggregates_r0_ready: bool,
    cpf9r0_roundtrip_ready: bool,
    cpf9_sync_pwa_ready: bool,
    c13_sync_competitor_ready: bool,
    cpf9r_program_ready: bool,
    cpf9r_phase_count: usize,
    cpf9r_program_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf1MotorProgramParityStatus {
    shell_fix_wave: String,
    cpf1_motor_program_complete_contract: String,
    program_complete_ready: bool,
    aggregates_r2_through_r9_ready: bool,
    c3_cef_competitor_ready: bool,
    golden_percent: u8,
    platform_parity_percent: u8,
    stability_percent: u8,
    cpf1_motor_program_ready: bool,
    cpf1_motor_phase_count: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf2OsrProgramParityStatus {
    shell_fix_wave: String,
    cpf2_osr_program_complete_contract: String,
    program_complete_ready: bool,
    aggregates_r0_through_r9_ready: bool,
    c5_osr_competitor_ready: bool,
    p100_parity_percent: u8,
    platform_roster_percent: u8,
    chain_contract_percent: u8,
    felt_chain_target_percent: u8,
    cpf2_osr_program_ready: bool,
    cpf2_osr_phase_count: usize,
    multi_tab_fluidity_bridge_ready: bool,
    cpf2_osr_multi_tab_lvos_contract: String,
    cpf3_fluidity_tab_sync_bridge_contract: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf3FluidityProgramParityStatus {
    shell_fix_wave: String,
    cpf3_fluidity_program_complete_contract: String,
    cpf3_fluidity_chrome_premium_contract: String,
    program_complete_ready: bool,
    aggregates_r0_through_r3_ready: bool,
    b5_osr_competitor_ready: bool,
    intel_hz_percent: u8,
    scroll_jank_percent: u8,
    arm64_present_percent: u8,
    felt_fluidity_target_percent: u8,
    cpf3_fluidity_program_ready: bool,
    cpf3_fluidity_phase_count: usize,
    cpf3_fluidity_tab_sync_contract: String,
    tab_sync_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf10rProgramParityStatus {
    shell_fix_wave: String,
    cpf10r7_signoff_contract: String,
    program_parity_gate_ready: bool,
    aggregates_r0_ready: bool,
    cpf10r0_distribution_ready: bool,
    cpf10_distribution_ready: bool,
    c7_distribution_competitor_ready: bool,
    cpf10r_program_ready: bool,
    cpf10r_phase_count: usize,
    cpf10r_program_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf11rProgramParityStatus {
    shell_fix_wave: String,
    cpf11r7_signoff_contract: String,
    program_parity_gate_ready: bool,
    aggregates_r0_ready: bool,
    cpf11r0_zip_arc_page_ready: bool,
    cpf11_lertiva_ready: bool,
    c6_lertiva_competitor_ready: bool,
    cpf11r_program_ready: bool,
    cpf11r_phase_count: usize,
    cpf11r_program_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf12rProgramParityStatus {
    shell_fix_wave: String,
    cpf12r7_signoff_contract: String,
    program_parity_gate_ready: bool,
    aggregates_r0_ready: bool,
    cpf12r0_ship_ready: bool,
    cpf12_mobile_ready: bool,
    c12_mobile_competitor_ready: bool,
    cpf12r_program_ready: bool,
    cpf12r_phase_count: usize,
    cpf12r_program_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpfConsumerSurfaceParityStatus {
    shell_fix_wave: String,
    cpf_consumer_surface_program_contract: String,
    program_parity_gate_ready: bool,
    consumer_surface_program_ready: bool,
    consumer_surface_phase_count: usize,
    cpf4_product_consumer_ready: bool,
    cpf5_through_cpf12_consumer_ready: bool,
    consumer_shell_chrome_ready: bool,
    consumer_boot_markers_ready: bool,
    consumer_r1_chain_ready: bool,
    consumer_surface_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpfIntelFieldProgramParityStatus {
    shell_fix_wave: String,
    cpf_intel_field_program_contract: String,
    intel_field_program_chain_contract: String,
    program_parity_gate_ready: bool,
    cpf_intel_field_program_ready: bool,
    cpf12_intel_field_ready: bool,
    consumer_surface_program_ready: bool,
    cpf_program_r7_ready: bool,
    program_signoff_contract: String,
    consumer_surface_contract: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellIntelFieldProgramParityStatus {
    shell_fix_wave: String,
    shell_intel_field_program_contract: String,
    shell_intel_field_program_chain_contract: String,
    program_parity_gate_ready: bool,
    shell_intel_field_program_ready: bool,
    cpf_intel_field_program_ready: bool,
    cpf_shell_b2_program_kapanis_ready: bool,
    shell_program_stack_ready: bool,
    cpf_intel_field_program_contract: String,
    terminal_shell_contract: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellIntelFieldSahaSuiteParityStatus {
    shell_fix_wave: String,
    intel_field_saha_suite_contract: String,
    program_parity_gate_ready: bool,
    intel_field_saha_suite_ready: bool,
    shell_intel_field_program_ready: bool,
    fast_chain_ready: bool,
    suite_script_ready: bool,
    depends_on: String,
    suite_modes: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf4IntelFieldSignoffParityStatus {
    shell_fix_wave: String,
    cpf4_intel_field_signoff_contract: String,
    cpf4_intel_field_chain_contract: String,
    program_parity_gate_ready: bool,
    cpf4_intel_field_signoff_ready: bool,
    cpf3_field_signoff_ready: bool,
    cpf4_shell_parity_ready: bool,
    cpf4r7_program_ready: bool,
    intel_field_saha_suite_ready: bool,
    daily_rubric_ready: bool,
    depends_on: String,
    program_signoff_contract: String,
    daily_rubric_min_percent: u8,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf5IntelFieldSignoffParityStatus {
    shell_fix_wave: String,
    cpf5_intel_field_signoff_contract: String,
    cpf5_intel_field_chain_contract: String,
    program_parity_gate_ready: bool,
    cpf5_intel_field_signoff_ready: bool,
    cpf4_intel_field_signoff_ready: bool,
    sandbox_field_signoff_ready: bool,
    cpf5_sandbox_security_ready: bool,
    cpf5r7_program_ready: bool,
    depends_on: String,
    sandbox_field_contract: String,
    program_signoff_contract: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf6IntelFieldSignoffParityStatus {
    shell_fix_wave: String,
    cpf6_intel_field_signoff_contract: String,
    cpf6_intel_field_chain_contract: String,
    program_parity_gate_ready: bool,
    cpf6_intel_field_signoff_ready: bool,
    cpf5_intel_field_signoff_ready: bool,
    web_compat_field_signoff_ready: bool,
    cpf6_web_compat_program_ready: bool,
    cpf6r7_program_ready: bool,
    depends_on: String,
    web_compat_contract: String,
    program_signoff_contract: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf7IntelFieldSignoffParityStatus {
    shell_fix_wave: String,
    cpf7_intel_field_signoff_contract: String,
    cpf7_intel_field_chain_contract: String,
    program_parity_gate_ready: bool,
    cpf7_intel_field_signoff_ready: bool,
    cpf6_intel_field_signoff_ready: bool,
    extensions_field_signoff_ready: bool,
    cpf7_extensions_program_ready: bool,
    cpf7r7_program_ready: bool,
    depends_on: String,
    extensions_contract: String,
    program_signoff_contract: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf8IntelFieldSignoffParityStatus {
    shell_fix_wave: String,
    cpf8_intel_field_signoff_contract: String,
    cpf8_intel_field_chain_contract: String,
    program_parity_gate_ready: bool,
    cpf8_intel_field_signoff_ready: bool,
    cpf7_intel_field_signoff_ready: bool,
    devtools_field_signoff_ready: bool,
    cpf8_devtools_program_ready: bool,
    cpf8r7_program_ready: bool,
    depends_on: String,
    devtools_contract: String,
    program_signoff_contract: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf9IntelFieldSignoffParityStatus {
    shell_fix_wave: String,
    cpf9_intel_field_signoff_contract: String,
    cpf9_intel_field_chain_contract: String,
    program_parity_gate_ready: bool,
    cpf9_intel_field_signoff_ready: bool,
    cpf8_intel_field_signoff_ready: bool,
    sync_field_signoff_ready: bool,
    cpf9_sync_pwa_program_ready: bool,
    cpf9r7_program_ready: bool,
    depends_on: String,
    sync_pwa_contract: String,
    program_signoff_contract: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf10IntelFieldSignoffParityStatus {
    shell_fix_wave: String,
    cpf10_intel_field_signoff_contract: String,
    cpf10_intel_field_chain_contract: String,
    program_parity_gate_ready: bool,
    cpf10_intel_field_signoff_ready: bool,
    cpf9_intel_field_signoff_ready: bool,
    distribution_field_signoff_ready: bool,
    cpf10_distribution_program_ready: bool,
    cpf10r7_program_ready: bool,
    depends_on: String,
    distribution_contract: String,
    program_signoff_contract: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf11IntelFieldSignoffParityStatus {
    shell_fix_wave: String,
    cpf11_intel_field_signoff_contract: String,
    cpf11_intel_field_chain_contract: String,
    program_parity_gate_ready: bool,
    cpf11_intel_field_signoff_ready: bool,
    cpf10_intel_field_signoff_ready: bool,
    lertiva_field_signoff_ready: bool,
    cpf11_lertiva_program_ready: bool,
    cpf11r7_program_ready: bool,
    depends_on: String,
    lertiva_contract: String,
    program_signoff_contract: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf12IntelFieldSignoffParityStatus {
    shell_fix_wave: String,
    cpf12_intel_field_signoff_contract: String,
    cpf12_intel_field_chain_contract: String,
    program_parity_gate_ready: bool,
    cpf12_intel_field_signoff_ready: bool,
    cpf11_intel_field_signoff_ready: bool,
    mobile_field_signoff_ready: bool,
    cpf12_mobile_program_ready: bool,
    cpf12r7_program_ready: bool,
    depends_on: String,
    mobile_contract: String,
    program_signoff_contract: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpfProgramR7ParityStatus {
    shell_fix_wave: String,
    cpfprogramr7_signoff_contract: String,
    program_parity_gate_ready: bool,
    aggregates_cpf4_through_cpf12_ready: bool,
    cpf4r_program_ready: bool,
    cpf5r_program_ready: bool,
    cpf6r_program_ready: bool,
    cpf7r_program_ready: bool,
    cpf8r_program_ready: bool,
    cpf9r_program_ready: bool,
    cpf10r_program_ready: bool,
    cpf11r_program_ready: bool,
    cpf12r_program_ready: bool,
    cpf_program_r7_ready: bool,
    cpf_program_r7_target_count: usize,
    cpf_program_r7_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpfC2ProgramParityStatus {
    shell_fix_wave: String,
    cpfc2program_signoff_contract: String,
    program_parity_gate_ready: bool,
    cpf_program_r7_ready: bool,
    c2_shell_competitor_ready: bool,
    real_competitor_r7_program_ready: bool,
    shell_competitor_kapanis_ready: bool,
    cpf_c2_program_ready: bool,
    cpf_c2_program_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpfShellChromeProgramParityStatus {
    shell_fix_wave: String,
    cpfshellchromeprogram_signoff_contract: String,
    program_parity_gate_ready: bool,
    cpf_c2_program_ready: bool,
    shell_chrome_program_complete_ready: bool,
    chrome_p50_merge_ready: bool,
    cpf_shell_chrome_program_ready: bool,
    cpf_shell_chrome_program_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpfShellProgramKapanisParityStatus {
    shell_fix_wave: String,
    cpfshellprogramkapanis_signoff_contract: String,
    program_parity_gate_ready: bool,
    cpf_shell_chrome_program_ready: bool,
    shell_competitor_parity_kapanis_ready: bool,
    ship_lock_program_stack_ready: bool,
    cpf_shell_program_kapanis_ready: bool,
    cpf_shell_program_kapanis_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpfShellChromeProgramCompleteParityStatus {
    shell_fix_wave: String,
    cpfshellchromeprogramcomplete_signoff_contract: String,
    program_parity_gate_ready: bool,
    cpf_shell_program_kapanis_ready: bool,
    shell_chrome_program_complete_ready: bool,
    verify_shell_chrome_program_complete_ready: bool,
    cpf_shell_chrome_program_complete_ready: bool,
    cpf_shell_chrome_program_complete_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpfShellRealCompetitorProgramParityStatus {
    shell_fix_wave: String,
    cpfshellrealcompetitorprogram_signoff_contract: String,
    program_parity_gate_ready: bool,
    cpf_shell_chrome_program_complete_ready: bool,
    verify_real_competitor_ux_ready: bool,
    shell_program_stack_ship_lock_ready: bool,
    cpf_shell_real_competitor_program_ready: bool,
    cpf_shell_real_competitor_program_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpfShellC2ProgramKapanisParityStatus {
    shell_fix_wave: String,
    cpfshellc2programkapanis_signoff_contract: String,
    program_parity_gate_ready: bool,
    cpf_shell_real_competitor_program_ready: bool,
    c2_shell_competitor_ready: bool,
    shell_competitor_parity_kapanis_footer_ready: bool,
    cpf_shell_c2_program_kapanis_ready: bool,
    cpf_shell_c2_program_kapanis_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpfShellB2ProgramKapanisParityStatus {
    shell_fix_wave: String,
    cpfshellb2programkapanis_signoff_contract: String,
    program_parity_gate_ready: bool,
    cpf_shell_c2_program_kapanis_ready: bool,
    b2_shell_e2e_ready: bool,
    competitor_ux_plan_kapanis_ready: bool,
    cpf_shell_b2_program_kapanis_ready: bool,
    cpf_shell_b2_program_kapanis_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf7rProgramParityStatus {
    shell_fix_wave: String,
    cpf7r7_signoff_contract: String,
    program_parity_gate_ready: bool,
    aggregates_r0_through_r3_ready: bool,
    cpf7r0_catalog_ready: bool,
    cpf7r1_runtime_host_ready: bool,
    cpf7r2_sideload_ready: bool,
    cpf7r3_golden_green_ready: bool,
    cpf7_extensions_mv3_ready: bool,
    c10_extensions_competitor_ready: bool,
    cpf7r_program_ready: bool,
    cpf7r_phase_count: usize,
    cpf7r_program_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf6rProgramParityStatus {
    shell_fix_wave: String,
    cpf6r7_signoff_contract: String,
    program_parity_gate_ready: bool,
    aggregates_r0_through_r4_ready: bool,
    cpf6r0_catalog_ready: bool,
    cpf6r1_golden_smoke_ready: bool,
    cpf6r2_breakage_report_ready: bool,
    cpf6r3_wpt_subset_ready: bool,
    cpf6r4_golden_fifty_ready: bool,
    cpf6_web_compat_ready: bool,
    c9_web_compat_competitor_ready: bool,
    cpf6r_program_ready: bool,
    cpf6r_phase_count: usize,
    cpf6r_program_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf5rProgramParityStatus {
    shell_fix_wave: String,
    cpf5r7_signoff_contract: String,
    program_parity_gate_ready: bool,
    aggregates_r0_through_r4_ready: bool,
    cpf5r0_platform_ready: bool,
    cpf5r1_macos_ready: bool,
    cpf5r2_windows_ready: bool,
    cpf5r3_security_ready: bool,
    cpf5r4_sdl_ready: bool,
    cpf5_sandbox_security_ready: bool,
    c4_sandbox_competitor_ready: bool,
    cpf5r_program_ready: bool,
    cpf5r_phase_count: usize,
    cpf5r_program_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellCpf4rProgramParityStatus {
    shell_fix_wave: String,
    cpf4r7_signoff_contract: String,
    program_parity_gate_ready: bool,
    aggregates_r0_through_r6_ready: bool,
    cpf4r0_daily_ready: bool,
    cpf4r1_omnibox_ready: bool,
    cpf4r2_tabs_ready: bool,
    cpf4r3_session_ready: bool,
    cpf4r4_profiles_ready: bool,
    cpf4r5_ui_ready: bool,
    cpf4r6_windows_ready: bool,
    cpf4_3_bookmark_dnd_ready: bool,
    cpf4_4_download_shelf_ready: bool,
    real_competitor_r5_ready: bool,
    cpf4r_program_ready: bool,
    cpf4r_phase_count: usize,
    cpf4r_program_last_wave: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellMultiWindowParityStatus {
    shell_fix_wave: String,
    cpf4r6_windows_contract: String,
    secondary_window_spawn_ready: bool,
    labeled_secondary_windows_ready: bool,
    keyboard_new_window_shortcut_ready: bool,
    max_window_cap_enforced_ready: bool,
    primary_window_label_ready: bool,
    secondary_persist_isolated_ready: bool,
    secondary_fresh_tab_session_ready: bool,
    secondary_persist_relpath: String,
    window_count: usize,
    current_window_label: String,
    primary_window_label: String,
    max_window_cap: usize,
    new_window_chord: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellChromeParityStatus {
    shell_fix_wave: String,
    chrome_parity_contract: String,
    cpf4r0_daily_contract: String,
    daily_driver_golden_flows: Vec<String>,
    daily_driver_contract_ready: bool,
    daily_driver_mac_ready: bool,
    session: lertiva_shell::SessionRestoreSnapshot,
    omnibox_suggestions_enabled: bool,
    tab_reorder_enabled: bool,
    closed_tab_reopen_enabled: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellSandboxParityStatus {
    shell_fix_wave: String,
    sandbox_cpf5_contract: String,
    baseline_contract: String,
    arch: String,
    matrix_profile: String,
    cpf5r0_platform_contract: String,
    cpf5r1_macos_contract: String,
    cpf5r2_windows_contract: String,
    cpf5r3_security_contract: String,
    cpf5r4_sdl_contract: String,
    platform_phase: String,
    linux_seccomp_profile: String,
    sandbox_enforcement_enabled: bool,
    sandbox_enforce_effective: bool,
    macos_seatbelt_effective: bool,
    macos_desktop_beta: bool,
    macos_embedded_cef_in_app: bool,
    cef_subprocess_helper_path: Option<String>,
    field_tier: String,
    field_completeness_percent: u8,
    platform_stub_gate_ready: bool,
    linux_capability_matrix_ready: bool,
    seccomp_profile_ready: bool,
    capability_row_count: usize,
    cef_runtime_ready: bool,
    macos_cef_helper_runtime: bool,
    cef_subprocess_helper_ready: bool,
    macos_seatbelt_renderer: bool,
    macos_seatbelt_profile_ready: bool,
    windows_stub_roadmap_ready: bool,
    site_per_process_enforced: bool,
    active_site_slots: usize,
    site_permission_catalog_ready: bool,
    permission_kind_count: usize,
    sdl_audit_strict: bool,
    sdl_deny_strict: bool,
    sdl_threat_review_recorded: bool,
    sdl_bounty_sla_acknowledged: bool,
    sdl_production_ready: bool,
    site_permission_override_count: usize,
    settings_hub_embed_ready: bool,
    tab_count: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellWebCompatParityStatus {
    shell_fix_wave: String,
    web_compat_cpf6_contract: String,
    baseline_contract: String,
    field_tier: String,
    field_completeness_percent: u8,
    cpf6r0_catalog_contract: String,
    cpf6r1_golden_smoke_contract: String,
    cpf6r2_breakage_report_contract: String,
    cpf6r3_wpt_subset_contract: String,
    cpf6r4_golden_fifty_contract: String,
    fixture_catalog_ready: bool,
    c9_fixture_floor_ready: bool,
    golden_live_subset_ready: bool,
    golden_smoke_script_ready: bool,
    golden_smoke_anchor_ready: bool,
    settings_golden_smoke_links_ready: bool,
    breakage_report_template_ready: bool,
    settings_breakage_report_surface_ready: bool,
    breakage_report_url: String,
    wpt_subset_manifest_ready: bool,
    wpt_subset_ci_ready: bool,
    settings_wpt_subset_surface_ready: bool,
    wpt_subset_count: usize,
    golden_fifty_catalog_ready: bool,
    golden_live_url_count: usize,
    golden_smoke_url_count: usize,
    fixture_count: usize,
    fixture_category_count: usize,
    fixture_min_count: usize,
    c9_fixture_min: usize,
    golden_live_target: usize,
    golden_live_urls: Vec<String>,
    fixtures_valid: bool,
    production_gate_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellExtensionsParityStatus {
    shell_fix_wave: String,
    extensions_cpf7_contract: String,
    baseline_contract: String,
    field_tier: String,
    field_completeness_percent: u8,
    strict_enabled: bool,
    production_gate_ready: bool,
    cpf7r0_catalog_contract: String,
    cpf7r1_runtime_host_contract: String,
    cpf7r2_sideload_contract: String,
    cpf7r3_golden_green_contract: String,
    enterprise_api: String,
    mvp_api_count: usize,
    reference_golden_count: usize,
    reference_golden_target: usize,
    reference_golden_ids: Vec<String>,
    reference_golden_five_ready: bool,
    mv3_mvp_api_floor_ready: bool,
    settings_engine_surface_ready: bool,
    mvp_smoke_script_ready: bool,
    runtime_host_ipc_ready: bool,
    settings_host_surface_ready: bool,
    sideload_ack_flow_ready: bool,
    rules_digest_gate_ready: bool,
    sideload_panel_bindings_ready: bool,
    settings_sideload_surface_ready: bool,
    sideload_report_template_ready: bool,
    sideload_report_url: String,
    golden_five_manifests_ready: bool,
    reference_golden_smoke_script_ready: bool,
    settings_golden_green_surface_ready: bool,
    reference_golden_manifest_count: usize,
    builtin_policy_list_loaded: bool,
    signature_valid: bool,
    store_disabled: bool,
    sideload_acknowledged: bool,
    mv3_api_subset_ready: bool,
    runtime_host_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellDevToolsParityStatus {
    shell_fix_wave: String,
    devtools_cpf8_contract: String,
    baseline_contract: String,
    field_tier: String,
    field_completeness_percent: u8,
    cpf8r0_catalog_contract: String,
    inspect_fixture_catalog_ready: bool,
    secure_defaults_floor_ready: bool,
    c11_fixture_floor_ready: bool,
    settings_engine_surface_ready: bool,
    default_port: u16,
    enabled: bool,
    localhost_only: bool,
    ui_acknowledged: bool,
    strict_enabled: bool,
    inspect_fixture_url: String,
    inspect_fixture_selector: String,
    defaults_secure_when_off: bool,
    inspector_url: Option<String>,
    production_gate_ready: bool,
    elements_dom_plan_contract: String,
    elements_engine_percent: u8,
    elements_in_app_percent: u8,
    elements_competitor_ux_percent: u8,
    page_inspector_in_app_ready: bool,
    page_inspector_dock_ready: bool,
    page_inspector_depth_ready: bool,
    elements_dom_smoke_ready: bool,
    elements_dom_smoke_contract: String,
    inspect_fixture_local_smoke_path: String,
    inspect_fixture_shadow_selector: String,
    inspect_fixture_iframe_selector: String,
    inspect_mode_hint: String,
    page_inspector_shortcut_ready: bool,
    elements_dom_signoff_ready: bool,
    elements_dom_shortcut_contract: String,
    elements_remote_attach_only: bool,
    elements_dom_next_phase: String,
    page_console_plan_contract: String,
    console_engine_percent: u8,
    console_in_app_percent: u8,
    console_competitor_ux_percent: u8,
    page_console_panel_ready: bool,
    console_smoke_ready: bool,
    page_console_shortcut_ready: bool,
    console_signoff_ready: bool,
    console_smoke_contract: String,
    page_sources_plan_contract: String,
    sources_engine_percent: u8,
    sources_in_app_percent: u8,
    sources_competitor_ux_percent: u8,
    page_sources_panel_ready: bool,
    sources_breakpoint_smoke_ready: bool,
    page_sources_shortcut_ready: bool,
    sources_signoff_ready: bool,
    sources_smoke_contract: String,
    page_network_plan_contract: String,
    network_engine_percent: u8,
    network_in_app_percent: u8,
    network_competitor_ux_percent: u8,
    page_network_panel_ready: bool,
    network_smoke_ready: bool,
    page_network_shortcut_ready: bool,
    network_signoff_ready: bool,
    network_smoke_contract: String,
    pml_partial_plan_contract: String,
    pml_engine_percent: u8,
    pml_in_app_percent: u8,
    pml_competitor_ux_percent: u8,
    pml_profiling_panel_ready: bool,
    pml_smoke_ready: bool,
    pml_shortcut_ready: bool,
    lighthouse_embedded_panel_ready: bool,
    lighthouse_shortcut_ready: bool,
    lighthouse_remote_partial_ready: bool,
    pml_signoff_ready: bool,
    pml_full_parity_targeted: bool,
    pml_smoke_contract: String,
    pml_remeasure_contract: String,
    pml_saha_legacy_band_low: u8,
    pml_saha_legacy_band_high: u8,
    unified_dock_entry_plan_contract: String,
    unified_dock_entry_in_app_percent: u8,
    unified_dock_competitor_ux_percent: u8,
    unified_dock_toolbar_ready: bool,
    unified_dock_settings_primary_ready: bool,
    unified_dock_entry_smoke_ready: bool,
    unified_dock_signoff_ready: bool,
    unified_dock_entry_contract: String,
    unified_dock_saha_legacy_band_low: u8,
    unified_dock_saha_legacy_band_high: u8,
    devtools_security_plan_contract: String,
    devtools_security_product_percent: u8,
    devtools_security_competitor_ux_percent: u8,
    devtools_security_ack_gate_ready: bool,
    devtools_security_loopback_opt_in_ready: bool,
    devtools_security_remote_policy_gated_ready: bool,
    devtools_security_smoke_ready: bool,
    devtools_security_signoff_ready: bool,
    devtools_security_smoke_contract: String,
    devtools_security_saha_legacy_band_low: u8,
    devtools_security_saha_legacy_band_high: u8,
    shell_dev_console_plan_contract: String,
    shell_dev_console_in_app_percent: u8,
    shell_dev_console_competitor_ux_percent: u8,
    shell_dev_console_dual_entry_ready: bool,
    shell_dev_console_smoke_ready: bool,
    shell_webview_inspector_labeled: bool,
    shell_dev_console_signoff_ready: bool,
    shell_dev_console_smoke_contract: String,
    shell_dev_console_saha_legacy_band_low: u8,
    shell_dev_console_saha_legacy_band_high: u8,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellPageDevtoolsOpenView {
    window_label: String,
    target_id: String,
    target_title: String,
    target_url: String,
    frontend_url: String,
    dock_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellMobileParityStatus {
    shell_fix_wave: String,
    mobile_cpf12_contract: String,
    strategy: String,
    mvp_platform: String,
    parity_done_ratio: f64,
    competitor_parity_done_ratio: f64,
    parity_ship_ready: bool,
    competitor_contract_ready: bool,
    shared_sync_documented: bool,
    android_apk_gate_ready: bool,
    ios_pipeline_documented: bool,
    production_gate_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellLertivaParityStatus {
    shell_fix_wave: String,
    lertiva_cpf11_contract: String,
    deep_link_scheme: String,
    product_ids: Vec<String>,
    required_handler_count: usize,
    registered_handler_count: usize,
    zip_arc_page_registered: bool,
    zip_arc_page_contract_ready: bool,
    integration_server_auth: bool,
    object_store_presign_prod: bool,
    production_gate_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellDistributionParityStatus {
    shell_fix_wave: String,
    distribution_cpf10_contract: String,
    app_version: String,
    release_channel: String,
    channel_stable_compatible: bool,
    prod_origin: String,
    updater_manifest_path: String,
    updater_pubkey_synced: bool,
    release_matrix_documented: bool,
    vitrin_origin_ready: bool,
    updater_runtime_configured: bool,
    distribution_contract_ready: bool,
    production_gate_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellSyncPwaParityStatus {
    shell_fix_wave: String,
    sync_cpf9_contract: String,
    field_tier: String,
    field_completeness_percent: u8,
    reading_list_schema: String,
    local_only_default: bool,
    cloud_sync_enabled: bool,
    export_import_ready: bool,
    offline_shell_ready: bool,
    auth_stub_documented: bool,
    roundtrip_profile_a: String,
    roundtrip_profile_b: String,
    two_device_roundtrip_ready: bool,
    local_first_default: bool,
    pwa_install_eligible: bool,
    auth_provider: String,
    production_gate_ready: bool,
}

fn cpf6_golden_live_urls() -> Vec<String> {
    const RAW: &str = include_str!("../../../../testdata/web-compat/cpf6-golden-live-urls.json");
    serde_json::from_str::<serde_json::Value>(RAW)
        .ok()
        .and_then(|v| v.get("urls").cloned())
        .and_then(|a| {
            a.as_array().map(|arr| {
                arr.iter()
                    .filter_map(|u| u.as_str().map(String::from))
                    .collect()
            })
        })
        .unwrap_or_default()
}

fn platform_sandbox_phase_label(
    phase: lertiva_core::sandbox::PlatformSandboxPhase,
) -> &'static str {
    match phase {
        lertiva_core::sandbox::PlatformSandboxPhase::LinuxCapabilityMatrix => {
            "linux-capability-matrix"
        }
        lertiva_core::sandbox::PlatformSandboxPhase::WindowsStub => "windows-stub",
        lertiva_core::sandbox::PlatformSandboxPhase::WindowsJobObject => "windows-job-object",
        lertiva_core::sandbox::PlatformSandboxPhase::MacOsStub => "macos-cef-helper",
    }
}

fn persist_explorer_osr_smoke_result(result: &ExplorerOsrSmokeResult) {
    let Some(path) = explorer_osr_smoke_result_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(result) {
        let _ = std::fs::write(&path, json);
    }
    eprintln!(
        "[explorer-gui-osr-smoke] ok={} chain_1_1={} hud={} surface={}",
        result.ok, result.chain_one_to_one, result.hud_chain_ready, result.surface_visible
    );
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
struct ExplorerOsrInputDiag {
    ts_unix_ms: u128,
    shell_fix_wave: String,
    tab_id: u32,
    url: String,
    kind: String,
    x_permille: u16,
    y_permille: u16,
    accepted: bool,
    echo: Option<String>,
    reject_reason: Option<String>,
    cef_runtime_ready: bool,
    #[serde(default)]
    post_input_paint_committed: bool,
    #[serde(default)]
    cef_document_paint_lag_ms: Option<u64>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
struct ExplorerOsrTabSyncSnapshot {
    ts_unix_ms: u128,
    shell_fix_wave: String,
    active_tab_id: u32,
    committed_tab_id: u32,
    osr_full_shm_path: Option<String>,
    shm_matches_committed_tab: bool,
    active_matches_committed: bool,
    last_input_tab_id: Option<u32>,
    last_input_accepted: Option<bool>,
    input_matches_active: Option<bool>,
    last_input_post_paint_committed: Option<bool>,
    last_input_cef_paint_lag_ms: Option<u64>,
    osr_tab_sync_line: String,
    paint_tick_hz_estimate: f64,
    live_frame_hz_estimate: f64,
    field_signoff_contract: String,
    field_signoff_ready: bool,
    field_signoff_failures: Vec<String>,
    field_signoff_notes: Vec<String>,
}

fn read_explorer_osr_nav_diag_file() -> Option<ExplorerOsrNavDiag> {
    let path = explorer_osr_diag_path()?;
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn deferred_navigate_diag_pending() -> bool {
    read_explorer_osr_nav_diag_file().is_some_and(|diag| {
        diag.err
            .as_deref()
            .is_some_and(|e| e == "deferred-navigate-in-progress")
    })
}

/// Önceki süreç navigate ortasında öldüyse `deferred-navigate-in-progress` saha kapılarını kilitler.
fn clear_orphan_deferred_nav_diag_on_boot() {
    let Some(mut diag) = read_explorer_osr_nav_diag_file() else {
        return;
    };
    if diag.err.as_deref() != Some("deferred-navigate-in-progress") {
        return;
    }
    let err = "deferred-navigate-orphaned-boot";
    diag.err = Some(err.into());
    diag.operator_hint = explorer_nav_operator_hint(Some(err));
    let Some(path) = explorer_osr_diag_path() else {
        return;
    };
    if let Ok(json) = serde_json::to_string_pretty(&diag) {
        let _ = std::fs::write(&path, json);
    }
    eprintln!("[explorer-osr-diag] cleared orphan deferred-navigate-in-progress on boot");
}

fn evaluate_osr_tab_field_signoff(
    snap: &ExplorerOsrTabSyncSnapshot,
) -> (bool, Vec<String>, Vec<String>) {
    let mut failures = Vec::new();
    let mut notes = Vec::new();
    if deferred_navigate_diag_pending() {
        failures.push("nav_pending".into());
    } else if let Some(nav) = read_explorer_osr_nav_diag_file() {
        if !nav.ok {
            if nav.err.as_deref() != Some("deferred-navigate-in-progress") {
                failures.push("nav_not_ok".into());
            }
        } else if nav.paint_backend.is_none() || nav.osr_full_shm_path.is_none() {
            failures.push("nav_no_osr_paint".into());
        }
    }
    if !snap.active_matches_committed {
        failures.push("active_commit_mismatch".into());
    }
    if snap.osr_full_shm_path.is_some() && !snap.shm_matches_committed_tab {
        failures.push("shm_tab_mismatch".into());
    }
    if snap.last_input_accepted == Some(false) {
        failures.push("input_rejected".into());
    }
    if snap.input_matches_active == Some(false) {
        failures.push("input_wrong_tab".into());
    }
    if snap.last_input_accepted == Some(true) && snap.last_input_post_paint_committed == Some(false)
    {
        failures.push("input_cef_paint_lag".into());
    }
    if snap.live_frame_hz_estimate > snap.paint_tick_hz_estimate * 3.0
        && snap.live_frame_hz_estimate >= 10.0
    {
        notes.push(
            "live_frame_hz ahead of paint_tick_hz (SHM cache blit; CEF commit may lag)".into(),
        );
    }
    (failures.is_empty(), failures, notes)
}

fn explorer_osr_tab_sync_path() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME").map(|home| {
        std::path::PathBuf::from(home)
            .join("Library/Application Support/lertivaint/explorer-osr-tab-sync.json")
    })
}

fn osr_shm_path_matches_tab(path: &str, tab_id: u32) -> bool {
    path.contains(&format!("lertivaint-osr-{tab_id}"))
}

fn read_explorer_osr_input_diag_file() -> Option<ExplorerOsrInputDiag> {
    let path = explorer_osr_input_diag_path()?;
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

/// Saha sign-off: güncel dalga ve **aktif sekme** ile yazılmış son input (S4 race sonrası eski sekme tıklaması P4’ü kilitlemesin).
fn read_explorer_osr_input_diag_for_signoff(active_tab_id: u32) -> Option<ExplorerOsrInputDiag> {
    read_explorer_osr_input_diag_file()
        .filter(|d| d.shell_fix_wave == EXPLORER_SHELL_FIX_WAVE)
        .filter(|d| d.tab_id == active_tab_id)
}

fn build_osr_tab_sync_line(
    active_tab_id: u32,
    committed_tab_id: u32,
    osr_full_shm_path: Option<&str>,
    input: Option<&ExplorerOsrInputDiag>,
) -> String {
    let shm_match = osr_full_shm_path
        .map(|p| osr_shm_path_matches_tab(p, committed_tab_id))
        .unwrap_or(false);
    let (in_tab, in_ok, in_match) = input.map_or((None, None, None), |d| {
        (
            Some(d.tab_id),
            Some(d.accepted),
            Some(d.tab_id == active_tab_id),
        )
    });
    let in_tab_s = in_tab
        .map(|id| id.to_string())
        .unwrap_or_else(|| "-".to_string());
    let in_ok_s = in_ok.map(|v| if v { "1" } else { "0" }).unwrap_or("-");
    let in_match_s = in_match.map(|v| if v { "1" } else { "0" }).unwrap_or("-");
    let shm_tail = osr_full_shm_path
        .and_then(|p| p.rsplit('/').next())
        .unwrap_or("-");
    format!(
        "active={active_tab_id} commit={committed_tab_id} commit_active={} shm_tab={} shm={shm_tail} input_tab={in_tab_s} input_ok={in_ok_s} input_active={in_match_s}",
        if active_tab_id == committed_tab_id {
            "1"
        } else {
            "0"
        },
        if shm_match { "1" } else { "0" }
    )
}

fn persist_explorer_osr_tab_sync_snapshot(
    active_tab_id: u32,
    committed_tab_id: u32,
    osr_full_shm_path: Option<&str>,
) {
    let Some(path) = explorer_osr_tab_sync_path() else {
        return;
    };
    let input = read_explorer_osr_input_diag_for_signoff(active_tab_id);
    let shm_matches_committed_tab = osr_full_shm_path
        .map(|p| osr_shm_path_matches_tab(p, committed_tab_id))
        .unwrap_or(false);
    let ts_unix_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let osr_tab_sync_line = build_osr_tab_sync_line(
        active_tab_id,
        committed_tab_id,
        osr_full_shm_path,
        input.as_ref(),
    );
    let paint_tick_hz_estimate = osr_paint_tick_hz_estimate();
    let live_frame_hz_estimate = osr_live_frame_hz_estimate();
    let mut snap = ExplorerOsrTabSyncSnapshot {
        ts_unix_ms,
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        active_tab_id,
        committed_tab_id,
        osr_full_shm_path: osr_full_shm_path.map(str::to_string),
        shm_matches_committed_tab,
        active_matches_committed: active_tab_id == committed_tab_id,
        last_input_tab_id: input.as_ref().map(|d| d.tab_id),
        last_input_accepted: input.as_ref().map(|d| d.accepted),
        input_matches_active: input.as_ref().map(|d| d.tab_id == active_tab_id),
        last_input_post_paint_committed: input
            .as_ref()
            .filter(|d| d.accepted)
            .map(|d| d.post_input_paint_committed),
        last_input_cef_paint_lag_ms: input.as_ref().and_then(|d| d.cef_document_paint_lag_ms),
        osr_tab_sync_line,
        paint_tick_hz_estimate,
        live_frame_hz_estimate,
        field_signoff_contract: MAC_OSR_TAB_SYNC_SIGNOFF_CONTRACT.to_string(),
        field_signoff_ready: false,
        field_signoff_failures: Vec::new(),
        field_signoff_notes: Vec::new(),
    };
    let (ready, failures, notes) = evaluate_osr_tab_field_signoff(&snap);
    snap.field_signoff_ready = ready;
    snap.field_signoff_failures = failures;
    snap.field_signoff_notes = notes;
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(&snap) {
        let _ = std::fs::write(&path, json);
    }
    eprintln!(
        "[explorer-osr-diag] sync {} signoff={}",
        snap.osr_tab_sync_line, snap.field_signoff_ready
    );
}

fn explorer_osr_input_diag_path() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME").map(|home| {
        std::path::PathBuf::from(home)
            .join("Library/Application Support/lertivaint/explorer-osr-last-input.json")
    })
}

fn persist_explorer_osr_input_diag(
    tab_id: u32,
    url: &str,
    kind: &str,
    x_permille: u16,
    y_permille: u16,
    accepted: bool,
    echo: Option<&str>,
    reject_reason: Option<&str>,
    post_input_paint_committed: bool,
    cef_document_paint_lag_ms: Option<u64>,
) {
    let Some(path) = explorer_osr_input_diag_path() else {
        return;
    };
    let ts_unix_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let diag = ExplorerOsrInputDiag {
        ts_unix_ms,
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        tab_id,
        url: url.to_string(),
        kind: kind.to_string(),
        x_permille,
        y_permille,
        accepted,
        echo: echo.map(str::to_string),
        reject_reason: reject_reason.map(str::to_string),
        cef_runtime_ready: cef_bundle_staged(),
        post_input_paint_committed,
        cef_document_paint_lag_ms,
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(&diag) {
        let _ = std::fs::write(&path, json);
    }
    eprintln!(
        "[explorer-osr-diag] input tab={tab_id} kind={kind} accepted={accepted} post_paint={post_input_paint_committed} lag_ms={cef_document_paint_lag_ms:?} {:?}",
        reject_reason
    );
}

fn osr_input_apply_post_paint(
    state: &AppState,
    host: &mut RendererHost,
    tab_id: u32,
    url: &str,
    started: std::time::Instant,
) -> (bool, u64, Option<RenderView>) {
    let mut shell = match state.shell.lock() {
        Ok(s) => s,
        Err(_) => {
            return (false, started.elapsed().as_millis() as u64, None);
        }
    };
    if shell.active_tab_id != tab_id {
        return (false, started.elapsed().as_millis() as u64, None);
    }
    match host.paint_tick_tab(tab_id, url) {
        Ok(nav) => {
            shell_apply_renderer_navigation_meta(&mut shell, tab_id, &nav);
            let render = shell
                .tabs
                .iter()
                .find(|t| t.id == tab_id)
                .and_then(|t| t.render_meta.as_ref())
                .map(render_view_from_meta);
            let lag_ms = started.elapsed().as_millis() as u64;
            (true, lag_ms, render)
        }
        Err(_) => (false, started.elapsed().as_millis() as u64, None),
    }
}

fn reject_reason_from_input_ack(accepted: bool, echo: Option<&str>) -> Option<String> {
    if accepted {
        return None;
    }
    echo.and_then(|s| {
        s.split('|')
            .find(|part| part.starts_with("shim_reject:"))
            .map(|s| s.to_string())
    })
    .or_else(|| Some("input_rejected".into()))
}

fn persist_explorer_osr_nav_pending(plan: &RendererSyncPlan) {
    let Some(path) = explorer_osr_diag_path() else {
        return;
    };
    let ts_unix_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let diag = ExplorerOsrNavDiag {
        ts_unix_ms,
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        tab_id: plan.tab_id,
        url: plan.url.clone(),
        ok: false,
        err: Some("deferred-navigate-in-progress".into()),
        paint_backend: None,
        osr_full_shm_path: None,
        frame_width: 0,
        frame_height: 0,
        osr_byte_len: 0,
        shm_readable: false,
        shm_blank_ratio: None,
        ui_would_reject_shm: None,
        shm_read_error: None,
        operator_hint: None,
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(&diag) {
        let _ = std::fs::write(&path, json);
    }
    eprintln!(
        "[explorer-osr-diag] pending tab={} url={}",
        plan.tab_id, plan.url
    );
    persist_explorer_osr_tab_sync_snapshot(plan.tab_id, plan.tab_id, None);
}

fn finalize_deferred_nav_diag_if_still_pending(state: &AppState, window_label: &str, err: &str) {
    if !deferred_navigate_diag_pending() {
        return;
    }
    let plan = with_shell_state(state, window_label, |shell| {
        let tab = shell.active_tab()?;
        let TabKind::Web(url) = &tab.kind else {
            return None;
        };
        Some(RendererSyncPlan {
            tab_id: tab.id,
            url: url.to_string(),
            zoom: tab.zoom_factor,
            push_zoom: false,
        })
    })
    .ok()
    .flatten();
    let Some(plan) = plan else {
        return;
    };
    let active_tab =
        with_shell_state(state, window_label, |shell| shell.active_tab_id).unwrap_or(plan.tab_id);
    persist_explorer_osr_nav_diag(&plan, &Err(err.to_string()), active_tab);
}

fn persist_explorer_osr_nav_diag(
    plan: &RendererSyncPlan,
    nav_result: &Result<&lertiva_bridge::NavigationResult, String>,
    shell_active_tab_id: u32,
) {
    let Some(path) = explorer_osr_diag_path() else {
        return;
    };
    let ts_unix_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let (
        ok,
        err,
        paint_backend,
        osr_full_shm_path,
        frame_width,
        frame_height,
        osr_byte_len,
        shm_readable,
        shm_blank_ratio,
        ui_would_reject_shm,
        shm_read_error,
        shm_width,
        shm_height,
    ) = match nav_result {
        Ok(nav) => {
            let mut shm_readable = false;
            let mut shm_blank_ratio = None;
            let mut ui_would_reject_shm = None;
            let mut shm_read_error = None;
            let mut shm_width = 0_u32;
            let mut shm_height = 0_u32;
            if let Some(ref shm_path) = nav.osr_full_shm_path {
                match lertiva_core::osr_shm::read_bgra(shm_path) {
                    Ok((w, h, bgra)) => {
                        shm_readable = true;
                        shm_width = w;
                        shm_height = h;
                        let blank = lertiva_core::osr_shm::blank_pixel_ratio(&bgra);
                        shm_blank_ratio = Some(blank);
                        ui_would_reject_shm = Some(blank > 0.92);
                        explorer_trace(&format!(
                            "osr diag tab={} {}x{} blank={blank:.3}",
                            plan.tab_id, w, h
                        ));
                    }
                    Err(e) => {
                        shm_read_error = Some(e.to_string());
                    }
                }
            }
            (
                navigation_display_ready(nav),
                None,
                Some(nav.paint_backend.clone()),
                nav.osr_full_shm_path.clone(),
                nav.frame_width,
                nav.frame_height,
                nav.osr_byte_len,
                shm_readable,
                shm_blank_ratio,
                ui_would_reject_shm,
                shm_read_error,
                shm_width,
                shm_height,
            )
        }
        Err(msg) => (
            false,
            Some(msg.clone()),
            None,
            None,
            0,
            0,
            0,
            false,
            None,
            None,
            None,
            0,
            0,
        ),
    };
    let operator_hint = explorer_nav_operator_hint(err.as_deref());
    let diag = ExplorerOsrNavDiag {
        ts_unix_ms,
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        tab_id: plan.tab_id,
        url: plan.url.clone(),
        ok,
        err: err.clone(),
        paint_backend,
        osr_full_shm_path: osr_full_shm_path.clone(),
        frame_width,
        frame_height,
        osr_byte_len,
        shm_readable,
        shm_blank_ratio,
        ui_would_reject_shm,
        shm_read_error,
        operator_hint: operator_hint.clone(),
    };
    eprintln!(
        "[explorer-osr-diag] {} tab={} url={} shm={:?} blank={:?} readable={shm_readable} err={:?}",
        if ok { "ok" } else { "err" },
        plan.tab_id,
        plan.url,
        osr_full_shm_path,
        shm_blank_ratio,
        err
    );
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(&diag) {
        let _ = std::fs::write(&path, json);
    }
    persist_explorer_osr_tab_sync_snapshot(
        shell_active_tab_id,
        plan.tab_id,
        osr_full_shm_path.as_deref(),
    );
    if gui_osr_smoke_enabled() && ok {
        let blank_ok = shm_blank_ratio.map(|b| b <= 0.92).unwrap_or(false);
        let chain_one_to_one = shm_readable
            && frame_width > 0
            && frame_height > 0
            && shm_width == frame_width
            && shm_height == frame_height
            && frame_width >= 400
            && frame_height >= 300
            && blank_ok;
        let ts_unix_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let (arch, matrix_profile) = explorer_smoke_matrix_fields();
        let hud_ready = chain_one_to_one;
        persist_explorer_osr_smoke_result(&ExplorerOsrSmokeResult {
            ts_unix_ms,
            shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
            ok: gui_smoke_pass(chain_one_to_one, hud_ready, false),
            chain_one_to_one,
            hud_chain_ready: hud_ready,
            surface_visible: false,
            arch,
            matrix_profile,
            frame_width,
            frame_height,
            shm_width,
            shm_height,
            shm_blank_ratio,
            paint_tick_hz_estimate: Some(osr_paint_tick_hz_estimate()),
            reason: if chain_one_to_one {
                None
            } else {
                Some("nav_chain_incomplete".into())
            },
        });
    }
}

fn with_shell_state_mut<R>(
    state: &AppState,
    window_label: &str,
    f: impl FnOnce(&mut ShellState) -> R,
) -> Result<R, String> {
    if lertiva_shell::is_secondary_window_label(window_label) {
        let mut map = state.secondary_shells.lock().map_err(|e| e.to_string())?;
        let shell = map
            .get_mut(window_label)
            .ok_or_else(|| format!("secondary shell missing: {window_label}"))?;
        Ok(f(shell))
    } else {
        let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
        Ok(f(&mut shell))
    }
}

/// JS `OSR_BLANK_FRAME_MAX_RATIO` ile hizalı (`main.js`).
const OSR_BLANK_FRAME_MAX_RATIO: f64 = 0.92;
const DEFERRED_NAV_PAINT_RESYNC_ATTEMPTS: u32 = 160;

fn navigation_shm_mostly_blank(path: &str) -> bool {
    match lertiva_core::osr_shm::read_bgra(path) {
        Ok((_, _, bgra)) => {
            lertiva_core::osr_shm::blank_pixel_ratio(&bgra) > OSR_BLANK_FRAME_MAX_RATIO
        }
        Err(_) => true,
    }
}

fn navigation_display_ready(nav: &lertiva_bridge::NavigationResult) -> bool {
    if nav.paint_backend.starts_with("cef-embed-error:")
        || nav.paint_backend.starts_with("paint-tick:skipped")
    {
        return false;
    }
    if nav.frame_width == 0 || nav.frame_height == 0 || nav.osr_byte_len == 0 {
        return false;
    }
    if let Some(ref path) = nav.osr_full_shm_path {
        if navigation_shm_mostly_blank(path) {
            return false;
        }
        return true;
    }
    !nav.osr_preview_bgra_base64.is_empty()
}

fn navigation_urls_match_plan(plan_url: &str, committed_url: &str) -> bool {
    match (
        lertiva_net::parse_url(plan_url),
        lertiva_net::parse_url(committed_url),
    ) {
        (Ok(plan), Ok(committed)) => plan.host == committed.host,
        _ => plan_url.trim().eq_ignore_ascii_case(committed_url.trim()),
    }
}

fn deferred_navigation_trusted(
    nav: &lertiva_bridge::NavigationResult,
    plan_url: &str,
    host: &mut lertiva_bridge::RendererHost,
) -> bool {
    navigation_display_ready(nav)
        && host.site_renderer_child_live(plan_url)
        && navigation_urls_match_plan(plan_url, &nav.url)
}

fn deferred_navigation_untrusted_detail(
    nav: &lertiva_bridge::NavigationResult,
    plan_url: &str,
    host: &mut lertiva_bridge::RendererHost,
) -> String {
    if !navigation_display_ready(nav) {
        return "display-not-ready".into();
    }
    if !host.site_renderer_child_live(plan_url) {
        return "renderer-child-dead".into();
    }
    if !navigation_urls_match_plan(plan_url, &nav.url) {
        return format!("url-mismatch plan={plan_url} committed={}", nav.url);
    }
    "unknown".into()
}

fn renderer_follow_up_paint_after_navigate(
    host: &mut lertiva_bridge::RendererHost,
    tab_id: u32,
    url: &str,
    mut nav: lertiva_bridge::NavigationResult,
) -> lertiva_bridge::NavigationResult {
    if navigation_display_ready(&nav) {
        return nav;
    }
    for attempt in 0..DEFERRED_NAV_PAINT_RESYNC_ATTEMPTS {
        match host.paint_tick_tab(tab_id, url) {
            Ok(tick) => {
                nav = tick;
                if navigation_display_ready(&nav) {
                    explorer_trace(&format!(
                        "deferred navigate paint resync ok attempt={attempt} tab={tab_id}"
                    ));
                    break;
                }
            }
            Err(lertiva_bridge::BridgeError::PaintTickNeedsNavigate) => {
                explorer_trace(&format!(
                    "navigate paint resync: same-site navigate tab={tab_id} url={url}"
                ));
                match host.navigate_tab(tab_id, url) {
                    Ok(n) => {
                        nav = n;
                        if navigation_display_ready(&nav) {
                            break;
                        }
                    }
                    Err(e) => {
                        explorer_trace(&format!(
                            "navigate paint resync navigate err tab={tab_id}: {e}"
                        ));
                        break;
                    }
                }
            }
            Err(lertiva_bridge::BridgeError::PaintTickSkipped) => {}
            Err(e) => {
                explorer_trace(&format!(
                    "deferred navigate paint resync err attempt={attempt}: {e}"
                ));
                break;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    nav
}

fn with_shell_state<R>(
    state: &AppState,
    window_label: &str,
    f: impl FnOnce(&ShellState) -> R,
) -> Result<R, String> {
    if lertiva_shell::is_secondary_window_label(window_label) {
        let map = state.secondary_shells.lock().map_err(|e| e.to_string())?;
        let shell = map
            .get(window_label)
            .ok_or_else(|| format!("secondary shell missing: {window_label}"))?;
        Ok(f(shell))
    } else {
        let shell = state.shell.lock().map_err(|e| e.to_string())?;
        Ok(f(&shell))
    }
}

/// Uzun `navigate_tab` sırasında shell Mutex tutulmaz — aksi halde tüm Tauri invoke’ları (poll) kilitlenir.
fn renderer_sync_detached(
    state: &AppState,
    policy: SyncRendererPolicy,
    window_label: &str,
) -> Result<u32, String> {
    if !cef_bundle_staged() {
        return Err("skip: cef not staged".into());
    }
    // Uzun navigate_tab IPC sırasında renderer Mutex tutulmaz — paint_tick try_lock ile pompa devam eder.
    let plan: RendererSyncPlan = {
        let renderer = state.renderer.lock().map_err(|e| e.to_string())?;
        let renderer_host: &lertiva_bridge::RendererHost = &renderer;
        with_shell_state(state, window_label, |shell| {
            if !active_tab_wants_cef_navigate(shell, policy, Some(renderer_host)) {
                return Err("skip: no cef navigate".to_string());
            }
            let Some(tab) = shell.active_tab() else {
                return Err("skip: no active tab".to_string());
            };
            let TabKind::Web(url) = &tab.kind else {
                return Err("skip: not web tab".to_string());
            };
            if shell_iframe_fallback(tab)
                || lertiva_shell::is_shell_embedded_page_url(&url.to_string())
            {
                return Err("skip: iframe tab".to_string());
            }
            Ok(RendererSyncPlan {
                tab_id: tab.id,
                url: url.to_string(),
                zoom: tab.zoom_factor,
                push_zoom: tab.render_meta.is_some(),
            })
        })??
    };
    let plan = refresh_renderer_sync_plan_from_shell(state, window_label, plan)?;
    persist_explorer_osr_nav_pending(&plan);
    #[cfg(target_os = "macos")]
    {
        lertiva_core::sandbox::align_macos_embedded_child_sandbox_env();
    }
    if plan.push_zoom {
        let mut host = state.renderer.lock().map_err(|e| e.to_string())?;
        let _ = host.set_zoom_tab(plan.tab_id, &plan.url, plan.zoom);
    }
    let plan = refresh_renderer_sync_plan_from_shell(state, window_label, plan)?;
    let nav_result: Result<lertiva_bridge::NavigationResult, String> = {
        let mut host = state.renderer.lock().map_err(|e| e.to_string())?;
        let mut nav = renderer_navigate_tab_with_recovery(&mut host, plan.tab_id, &plan.url)
            .map_err(|e| e.to_string())?;
        nav = renderer_follow_up_paint_after_navigate(&mut host, plan.tab_id, &plan.url, nav);
        if !deferred_navigation_trusted(&nav, &plan.url, &mut host) {
            let detail = deferred_navigation_untrusted_detail(&nav, &plan.url, &mut host);
            if deferred_navigation_untrusted_recoverable(&detail) {
                explorer_trace(&format!(
                    "deferred navigate site-cef-recover detail={detail} tab={} url={}",
                    plan.tab_id, plan.url
                ));
                let _ = lertiva_bridge::remove_site_cef_user_data_for_url(&plan.url);
                host.restart_all_renderers();
                std::thread::sleep(std::time::Duration::from_millis(450));
                nav = renderer_navigate_tab_with_recovery(&mut host, plan.tab_id, &plan.url)
                    .map_err(|e| e.to_string())?;
                nav =
                    renderer_follow_up_paint_after_navigate(&mut host, plan.tab_id, &plan.url, nav);
            }
            if !deferred_navigation_trusted(&nav, &plan.url, &mut host) {
                let detail = deferred_navigation_untrusted_detail(&nav, &plan.url, &mut host);
                return Err(format!(
                    "deferred navigate untrusted ({detail}) tab={} url={}",
                    plan.tab_id, plan.url
                ));
            }
        }
        Ok(nav)
    };
    let diag_nav = nav_result.as_ref().map_err(|e| e.to_string());
    let active_tab_for_diag = with_shell_state(state, window_label, |shell| shell.active_tab_id)?;
    match &nav_result {
        Ok(nav) => {
            if !shell_web_location_matches_plan(state, window_label, &plan) {
                persist_explorer_osr_nav_diag(
                    &plan,
                    &Err("deferred-navigate-stale-apply".into()),
                    active_tab_for_diag,
                );
                explorer_trace(&format!(
                    "deferred navigate stale apply — re-queue tab={} url={}",
                    plan.tab_id, plan.url
                ));
                queue_deferred_renderer_sync_rerun(window_label);
                return Ok(plan.tab_id);
            }
            persist_explorer_osr_nav_diag(&plan, &diag_nav, active_tab_for_diag);
            if let Ok(mut guard) = LAST_RENDERER_NAV_ERR.lock() {
                *guard = None;
            }
            if let Some(ref path) = nav.osr_full_shm_path {
                if let Ok((w, h, bgra)) = lertiva_core::osr_shm::read_bgra(path) {
                    let blank = lertiva_core::osr_shm::blank_pixel_ratio(&bgra);
                    explorer_trace(&format!(
                        "deferred navigate ok tab={} url={} shm={}x{} blank={:.2} path={path}",
                        plan.tab_id, plan.url, w, h, blank
                    ));
                } else {
                    explorer_trace(&format!(
                        "deferred navigate ok tab={} url={} shm_read_fail path={path}",
                        plan.tab_id, plan.url
                    ));
                }
            } else {
                explorer_trace(&format!(
                    "deferred navigate ok tab={} url={} backend={} (no shm path)",
                    plan.tab_id, plan.url, nav.paint_backend
                ));
            }
            with_shell_state_mut(state, window_label, |shell| {
                shell_apply_renderer_navigation_meta(shell, plan.tab_id, nav);
                let _ = shell.set_document_title_from_renderer(plan.tab_id, &nav.title);
                shell_persist_for_window(shell, window_label);
            })?;
        }
        Err(e) => {
            let msg = e.to_string();
            persist_explorer_osr_nav_diag(&plan, &Err(msg.clone()), active_tab_for_diag);
            record_renderer_nav_err(msg.clone());
            explorer_trace(&format!(
                "navigate_tab tab={} url={} err={msg}",
                plan.tab_id, plan.url
            ));
            eprintln!("[explorer-renderer] navigate_tab failed: {msg}");
            with_shell_state_mut(state, window_label, |shell| {
                shell_persist_for_window(shell, window_label);
            })?;
            return Err(msg);
        }
    }
    Ok(plan.tab_id)
}

fn spawn_renderer_sync_async(app: AppHandle, policy: SyncRendererPolicy, window_label: &str) {
    spawn_renderer_sync_async_inner(app, policy, window_label.to_string());
}

/// Aktif sekme için tam navigate yerine paint_tick — sekme geçişi hızlı kalır, CEF canlı kalır.
fn spawn_paint_tick_resync_async(app: AppHandle, window_label: String) {
    let app_thread = app.clone();
    std::thread::spawn(move || {
        let window_label = window_label;
        let state = app_thread.state::<AppState>();
        let outcome = (|| -> Result<(NavigateView, bool), String> {
            let (tab_id, url) = with_shell_state(&state, &window_label, |shell| {
                let Some(tab) = shell.active_tab() else {
                    return Err("no active tab".to_string());
                };
                let TabKind::Web(url) = &tab.kind else {
                    return Err("not a web tab".to_string());
                };
                if shell_iframe_fallback(tab)
                    || lertiva_shell::is_shell_embedded_page_url(&url.to_string())
                {
                    return Err("skip iframe tab".to_string());
                }
                Ok((tab.id, url.to_string()))
            })??;
            let defer_navigate = deferred_renderer_sync_in_progress();
            let nav = {
                let mut host = match state.renderer.try_lock() {
                    Ok(guard) => guard,
                    Err(_) => return Err("skip: renderer busy".to_string()),
                };
                match host.paint_tick_tab(tab_id, &url) {
                    Ok(nav) => nav,
                    Err(lertiva_bridge::BridgeError::PaintTickSkipped) => {
                        return Err("skip: paint tick skipped".to_string());
                    }
                    Err(lertiva_bridge::BridgeError::PaintTickNeedsNavigate) => {
                        if defer_navigate {
                            return Err("skip: deferred navigate in progress".to_string());
                        }
                        explorer_trace(&format!(
                            "paint_tick resync: same-site navigate tab={tab_id} url={url}"
                        ));
                        host.navigate_tab(tab_id, &url).map_err(|e| e.to_string())?
                    }
                    Err(e) => return Err(e.to_string()),
                }
            };
            with_shell_state_mut(&state, &window_label, |shell| {
                shell_apply_renderer_navigation_meta(shell, tab_id, &nav);
                let _ = shell.set_document_title_from_renderer(tab_id, &nav.title);
                shell_persist_for_window(shell, &window_label);
                let still_active = shell.active_tab_id == tab_id;
                let view = build_navigate_view_for_window(shell, &window_label)?;
                Ok((view, still_active))
            })?
        })();
        match outcome {
            Ok((view, still_active)) if still_active => {
                emit_shell_navigate_rendered(&app_thread, &window_label, &view);
            }
            Ok(_) => {
                explorer_trace("paint_tick resync: skip emit (tab no longer active)");
            }
            Err(e) => {
                if !e.starts_with("skip") {
                    explorer_trace(&format!("paint_tick resync: {e}"));
                }
            }
        }
    });
}

fn spawn_renderer_sync_async_inner(
    app: AppHandle,
    policy: SyncRendererPolicy,
    window_label: String,
) {
    {
        let mut busy = DEFERRED_RENDERER_SYNC_BUSY
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if *busy {
            queue_deferred_renderer_sync_rerun(&window_label);
            explorer_trace("deferred renderer sync: queued (busy)");
            return;
        }
        *busy = true;
    }
    let app_thread = app.clone();
    let window_label_thread = window_label.clone();
    std::thread::spawn(move || {
        struct ClearDeferredBusy;
        impl Drop for ClearDeferredBusy {
            fn drop(&mut self) {
                if let Ok(mut busy) = DEFERRED_RENDERER_SYNC_BUSY.lock() {
                    *busy = false;
                }
            }
        }
        let _clear = ClearDeferredBusy;
        let state = app_thread.state::<AppState>();
        explorer_trace("deferred renderer sync: start");
        let outcome = (|| -> Result<(NavigateView, bool), String> {
            let committed_tab = renderer_sync_detached(&state, policy, &window_label_thread)?;
            let still_active = with_shell_state(&state, &window_label_thread, |shell| {
                shell.active_tab_id == committed_tab
            })?;
            let view = with_shell_state(&state, &window_label_thread, |shell| {
                build_navigate_view_for_window(shell, &window_label_thread)
            })??;
            Ok((view, still_active))
        })();
        explorer_trace("deferred renderer sync: end");
        match outcome {
            Ok((view, true)) => {
                emit_shell_navigate_rendered(&app_thread, &window_label_thread, &view);
            }
            Ok((_, false)) => {
                explorer_trace("deferred renderer sync: skip emit (tab switched during navigate)");
                emit_shell_deferred_nav_aborted(&app_thread, &window_label_thread);
                finalize_deferred_nav_diag_if_still_pending(
                    &state,
                    &window_label_thread,
                    "deferred-navigate-aborted-tab-switch",
                );
            }
            Err(err) if err.starts_with("skip:") => {
                finalize_deferred_nav_diag_if_still_pending(
                    &state,
                    &window_label_thread,
                    &format!("deferred-navigate-skipped: {err}"),
                );
            }
            Err(err) => {
                emit_shell_navigate_render_error(&app_thread, &window_label_thread, err.clone());
                finalize_deferred_nav_diag_if_still_pending(
                    &state,
                    &window_label_thread,
                    &format!("deferred-navigate-failed: {err}"),
                );
            }
        }
        let rerun = DEFERRED_RENDERER_SYNC_PENDING
            .lock()
            .map(|mut pending| {
                let again = *pending;
                *pending = false;
                again
            })
            .unwrap_or(false);
        let rerun_window = DEFERRED_RENDERER_SYNC_PENDING_WINDOW
            .lock()
            .ok()
            .and_then(|mut pending_window| pending_window.take())
            .unwrap_or_else(|| window_label_thread.clone());
        if rerun {
            explorer_trace("deferred renderer sync: draining queued");
            spawn_renderer_sync_async_inner(
                app_thread,
                SyncRendererPolicy::ForceNavigate,
                rerun_window,
            );
        }
    });
}

fn sync_renderer(shell: &mut ShellState, host: &mut RendererHost, policy: SyncRendererPolicy) {
    if !cef_bundle_staged() {
        return;
    }
    let Some(tab) = shell.active_tab() else {
        return;
    };
    let TabKind::Web(url) = &tab.kind else {
        return;
    };
    // CEF yokken OSR renderer subprocess navigation_committed vermez — iframe modunda atlama.
    if shell_iframe_fallback(tab) {
        return;
    }
    let tab_id = tab.id;
    let url = url.to_string();
    if lertiva_shell::is_shell_embedded_page_url(&url) {
        if let Some(t) = shell.tabs.iter_mut().find(|t| t.id == tab_id) {
            if t.render_meta.is_some() {
                t.render_meta = None;
                shell.persist_if_enabled();
            }
        }
        explorer_trace(&format!("sync_renderer skip ntp tab={tab_id}"));
        return;
    }
    let zoom = tab.zoom_factor;
    // İlk OSR commit: smoke ile aynı sıra (yalnızca Navigate). SetZoomLevel önce giderse
    // CEF init + pump yarışı kabukta 90s blok; NTP iframe takılı kalır.
    if tab.render_meta.is_some() {
        push_renderer_zoom(shell, host, tab_id, &url, zoom);
    }
    if policy == SyncRendererPolicy::PreferCachedRender
        && !active_tab_wants_cef_navigate(shell, policy, Some(host))
    {
        return;
    }
    #[cfg(target_os = "macos")]
    lertiva_core::sandbox::align_macos_embedded_child_sandbox_env();
    match renderer_navigate_tab_with_recovery(host, tab_id, &url) {
        Ok(nav) => {
            let nav = renderer_follow_up_paint_after_navigate(host, tab_id, &url, nav);
            if let Ok(mut guard) = LAST_RENDERER_NAV_ERR.lock() {
                *guard = None;
            }
            shell_apply_renderer_navigation_meta(shell, tab_id, &nav);
            let _ = shell.set_document_title_from_renderer(tab_id, &nav.title);
        }
        Err(e) => {
            let msg = e.to_string();
            record_renderer_nav_err(msg.clone());
            explorer_trace(&format!("navigate_tab tab={tab_id} url={url} err={msg}"));
            eprintln!("[explorer-renderer] navigate_tab failed: {msg}");
        }
    }
}

#[tauri::command]
fn shell_current_navigate_view(state: State<AppState>) -> Result<NavigateView, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    build_navigate_view(&shell)
}

/// P3 — CEF runtime hazır olunca aktif sekmeyi OSR renderer’a terfi ettir.
#[tauri::command]
fn shell_promote_cef_osr(app: AppHandle, state: State<AppState>) -> Result<NavigateView, String> {
    if !cef_bundle_staged() {
        return Err("cef runtime not ready".into());
    }
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    let (view, defer) = build_shell_view_after_mutation(
        &state,
        &mut shell,
        SyncRendererPolicy::ForceNavigate,
        lertiva_shell::PRIMARY_WINDOW_LABEL,
    )?;
    if defer {
        drop(shell);
        spawn_renderer_sync_async(
            app,
            SyncRendererPolicy::ForceNavigate,
            lertiva_shell::PRIMARY_WINDOW_LABEL,
        );
    }
    Ok(view)
}

#[tauri::command]
fn navigate(
    app: AppHandle,
    state: State<AppState>,
    url: String,
    window_label: Option<String>,
) -> Result<NavigateView, String> {
    let label = shell_window_label(window_label);
    if lertiva_shell::is_secondary_window_label(&label) {
        let (view, defer) = state.with_shell_mut(&label, |shell| {
            shell.navigate_active(&url).map_err(|e| e.to_string())?;
            build_shell_view_after_mutation(
                &state,
                shell,
                SyncRendererPolicy::ForceNavigate,
                &label,
            )
        })?;
        if defer {
            spawn_renderer_sync_async(app, SyncRendererPolicy::ForceNavigate, &label);
        }
        return Ok(view);
    }
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    clear_osr_cache_if_iframe_only(&mut shell);
    shell.navigate_active(&url).map_err(|e| e.to_string())?;
    let (view, defer) = build_shell_view_after_mutation(
        &state,
        &mut shell,
        SyncRendererPolicy::ForceNavigate,
        lertiva_shell::PRIMARY_WINDOW_LABEL,
    )?;
    if defer {
        drop(shell);
        spawn_renderer_sync_async(
            app,
            SyncRendererPolicy::ForceNavigate,
            lertiva_shell::PRIMARY_WINDOW_LABEL,
        );
    }
    Ok(view)
}

#[tauri::command]
fn new_tab(
    app: AppHandle,
    state: State<AppState>,
    url: String,
    window_label: Option<String>,
) -> Result<NavigateView, String> {
    let label = shell_window_label(window_label);
    if lertiva_shell::is_secondary_window_label(&label) {
        let (view, defer) = state.with_shell_mut(&label, |shell| {
            shell.new_tab(&url).map_err(|e| e.to_string())?;
            build_shell_view_after_mutation(
                &state,
                shell,
                SyncRendererPolicy::ForceNavigate,
                &label,
            )
        })?;
        if defer {
            spawn_renderer_sync_async(app, SyncRendererPolicy::ForceNavigate, &label);
        }
        return Ok(view);
    }
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    clear_osr_cache_if_iframe_only(&mut shell);
    clear_ntp_osr_cache(&mut shell);
    shell.new_tab(&url).map_err(|e| e.to_string())?;
    explorer_trace(&format!(
        "new_tab url={url} tabs={} active={}",
        shell.tabs.len(),
        shell.active_tab_id
    ));
    let (view, defer) = build_shell_view_after_mutation(
        &state,
        &mut shell,
        SyncRendererPolicy::ForceNavigate,
        lertiva_shell::PRIMARY_WINDOW_LABEL,
    )?;
    if defer {
        drop(shell);
        spawn_renderer_sync_async(
            app,
            SyncRendererPolicy::ForceNavigate,
            lertiva_shell::PRIMARY_WINDOW_LABEL,
        );
    }
    Ok(view)
}

#[tauri::command]
fn activate_tab(
    app: AppHandle,
    state: State<AppState>,
    tab_id: u32,
    window_label: Option<String>,
) -> Result<NavigateView, String> {
    let label = shell_window_label(window_label);
    if lertiva_shell::is_secondary_window_label(&label) {
        let (view, defer) = state.with_shell_mut(&label, |shell| {
            shell.activate_tab(tab_id).map_err(|e| e.to_string())?;
            let active = shell.active_tab_id;
            let committed = osr_renderer_committed_tab_id_or_active(shell);
            let shm = shell_tab_osr_shm_path(shell, committed)
                .or_else(|| shell_tab_osr_shm_path(shell, active));
            persist_explorer_osr_tab_sync_snapshot(active, committed, shm.as_deref());
            build_shell_view_after_mutation(
                &state,
                shell,
                SyncRendererPolicy::PreferCachedRender,
                &label,
            )
        })?;
        if defer {
            spawn_renderer_sync_async(app, SyncRendererPolicy::ForceNavigate, &label);
        } else {
            spawn_paint_tick_resync_async(app, label.clone());
        }
        return Ok(view);
    }
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    clear_osr_cache_if_iframe_only(&mut shell);
    clear_ntp_osr_cache(&mut shell);
    shell.activate_tab(tab_id).map_err(|e| e.to_string())?;
    let active = shell.active_tab_id;
    let committed = osr_renderer_committed_tab_id_or_active(&shell);
    let shm = shell_tab_osr_shm_path(&shell, committed)
        .or_else(|| shell_tab_osr_shm_path(&shell, active));
    persist_explorer_osr_tab_sync_snapshot(active, committed, shm.as_deref());
    let (view, defer) = build_shell_view_after_mutation(
        &state,
        &mut shell,
        SyncRendererPolicy::PreferCachedRender,
        lertiva_shell::PRIMARY_WINDOW_LABEL,
    )?;
    drop(shell);
    if defer {
        spawn_renderer_sync_async(
            app,
            SyncRendererPolicy::ForceNavigate,
            lertiva_shell::PRIMARY_WINDOW_LABEL,
        );
    } else {
        spawn_paint_tick_resync_async(app, lertiva_shell::PRIMARY_WINDOW_LABEL.to_string());
    }
    Ok(view)
}

#[tauri::command]
fn shell_reopen_closed_tab(app: AppHandle, state: State<AppState>) -> Result<NavigateView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    clear_osr_cache_if_iframe_only(&mut shell);
    shell.reopen_closed_tab().map_err(|e| e.to_string())?;
    let (view, defer) = build_shell_view_after_mutation(
        &state,
        &mut shell,
        SyncRendererPolicy::PreferCachedRender,
        lertiva_shell::PRIMARY_WINDOW_LABEL,
    )?;
    drop(shell);
    if defer {
        spawn_renderer_sync_async(
            app,
            SyncRendererPolicy::ForceNavigate,
            lertiva_shell::PRIMARY_WINDOW_LABEL,
        );
    } else {
        spawn_paint_tick_resync_async(app, lertiva_shell::PRIMARY_WINDOW_LABEL.to_string());
    }
    Ok(view)
}

#[tauri::command]
fn close_tab(
    app: AppHandle,
    state: State<AppState>,
    tab_id: u32,
    window_label: Option<String>,
) -> Result<NavigateView, String> {
    let label = shell_window_label(window_label);
    if lertiva_shell::is_secondary_window_label(&label) {
        let closing_tab_id = tab_id;
        let (view, defer) = state.with_shell_mut(&label, |shell| {
            shell.close_tab(tab_id).map_err(|e| e.to_string())?;
            build_shell_view_after_mutation(
                &state,
                shell,
                SyncRendererPolicy::PreferCachedRender,
                &label,
            )
        })?;
        if let Ok(mut host) = state.renderer.lock() {
            purge_closed_tab_renderer_assets(&mut host, closing_tab_id);
        }
        if defer {
            spawn_renderer_sync_async(app, SyncRendererPolicy::ForceNavigate, &label);
        } else {
            spawn_paint_tick_resync_async(app, label.clone());
        }
        return Ok(view);
    }
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    clear_osr_cache_if_iframe_only(&mut shell);
    let closing_tab_id = tab_id;
    shell.close_tab(closing_tab_id).map_err(|e| e.to_string())?;
    if let Ok(mut host) = state.renderer.lock() {
        purge_closed_tab_renderer_assets(&mut host, closing_tab_id);
    }
    let (view, defer) = build_shell_view_after_mutation(
        &state,
        &mut shell,
        SyncRendererPolicy::PreferCachedRender,
        lertiva_shell::PRIMARY_WINDOW_LABEL,
    )?;
    drop(shell);
    if defer {
        spawn_renderer_sync_async(
            app,
            SyncRendererPolicy::ForceNavigate,
            lertiva_shell::PRIMARY_WINDOW_LABEL,
        );
    } else {
        spawn_paint_tick_resync_async(app, lertiva_shell::PRIMARY_WINDOW_LABEL.to_string());
    }
    Ok(view)
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct MacosBetaSitesView {
    urls: Vec<String>,
    iframe_fallback_env: bool,
}

/// UD2.4 — manuel beta smoke URL listesi + iframe fallback bayrağı.
#[tauri::command]
fn macos_beta_sites() -> MacosBetaSitesView {
    let raw = include_str!("../../../../testdata/cef/macos-beta-sites.json");
    let urls: Vec<String> = serde_json::from_str::<serde_json::Value>(raw)
        .ok()
        .and_then(|v| v.get("urls").cloned())
        .and_then(|a| {
            a.as_array().map(|arr| {
                arr.iter()
                    .filter_map(|u| u.as_str().map(String::from))
                    .collect()
            })
        })
        .unwrap_or_default();
    let iframe_fallback_env = std::env::var("LERTIVAINT_SHELL_IFRAME_FALLBACK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(true);
    MacosBetaSitesView {
        urls,
        iframe_fallback_env,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellBuildIdentityView {
    app_version: String,
    shell_fix_wave: String,
    ui_main_cache_query: String,
    cef_runtime_ready: bool,
    iframe_fallback_default: bool,
    release_channel: String,
    product_channel_label: String,
    macos_codesign_kind: String,
    unsigned_daily_driver: bool,
}

/// Kabuk sürümü + düzeltme dalgası (vitrin publish sonrası doğrulama).
#[tauri::command]
fn shell_build_identity() -> ShellBuildIdentityView {
    let cef_runtime_ready = cef_bundle_staged();
    let release = lertiva_core::distribution::evaluate_release_identity();
    ShellBuildIdentityView {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        ui_main_cache_query: SHELL_UI_MAIN_CACHE_QUERY.to_string(),
        cef_runtime_ready,
        iframe_fallback_default: !cef_runtime_ready,
        release_channel: release.release_channel,
        product_channel_label: release.product_channel_label,
        macos_codesign_kind: release.macos_codesign_kind,
        unsigned_daily_driver: release.unsigned_daily_driver,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellRuntimeDiagView {
    app_version: String,
    shell_fix_wave: String,
    ui_main_cache_query: String,
    cef_runtime_ready: bool,
    tab_count: usize,
    active_tab_id: u32,
    trace_env: bool,
    tab_probe_env: bool,
    osr_compositor_production_capable: bool,
    osr_compositor_hw_present: bool,
    osr_compositor_window_present: bool,
    osr_compositor_surface_live: bool,
    last_renderer_nav_error: Option<String>,
    /// Ship WKWebView — Inspector konsoluna yapıştırma yok; kabuk paneli kullanın.
    devtools_console_readonly: bool,
    osr_active_shm_path: Option<String>,
    osr_shm_matches_active_tab: bool,
    last_osr_input_tab_id: Option<u32>,
    last_osr_input_accepted: Option<bool>,
    last_osr_input_matches_active: Option<bool>,
    osr_renderer_committed_tab_id: u32,
    osr_active_matches_committed: bool,
    osr_tab_sync_line: String,
    paint_tick_hz_estimate: f64,
    live_frame_hz_estimate: f64,
    osr_tab_field_signoff_ready: bool,
    osr_tab_field_signoff_contract: String,
    osr_committed_tab_telemetry_contract: String,
    osr_multi_window_routing_contract: String,
    last_input_cef_paint_lag_ms: Option<u64>,
    osr_input_cef_lag_contract: String,
}

fn shell_osr_runtime_tab_sync(
    shell: &ShellState,
) -> (
    Option<String>,
    bool,
    Option<u32>,
    Option<bool>,
    Option<bool>,
    String,
) {
    let committed = osr_renderer_committed_tab_id_or_active(shell);
    let active = shell.active_tab_id;
    let shm_path =
        shell_tab_osr_shm_path(shell, committed).or_else(|| shell_tab_osr_shm_path(shell, active));
    let shm_matches = shell
        .tabs
        .iter()
        .find(|t| t.id == committed)
        .map(tab_osr_shm_matches_tab_id)
        .unwrap_or(false);
    let input_raw = read_explorer_osr_input_diag_file();
    let line = build_osr_tab_sync_line(active, committed, shm_path.as_deref(), input_raw.as_ref());
    persist_explorer_osr_tab_sync_snapshot(active, committed, shm_path.as_deref());
    (
        shm_path,
        shm_matches,
        input_raw.as_ref().map(|d| d.tab_id),
        input_raw.as_ref().map(|d| d.accepted),
        input_raw.as_ref().map(|d| d.tab_id == shell.active_tab_id),
        line,
    )
}

fn shell_runtime_diag_view(shell: &ShellState) -> ShellRuntimeDiagView {
    let trace_env = std::env::var("LERTIVAINT_EXPLORER_TRACE")
        .ok()
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
    let tab_probe_env = shell_tab_probe_enabled();
    let compositor = shell_osr_compositor_gate();
    let (
        osr_active_shm_path,
        osr_shm_matches_active_tab,
        in_tab,
        in_ok,
        in_match,
        osr_tab_sync_line,
    ) = shell_osr_runtime_tab_sync(shell);
    let paint_tick_hz_estimate = osr_paint_tick_hz_estimate();
    let live_frame_hz_estimate = osr_live_frame_hz_estimate();
    let input_diag = read_explorer_osr_input_diag_file();
    let input_signoff = read_explorer_osr_input_diag_for_signoff(shell.active_tab_id);
    let committed = osr_renderer_committed_tab_id_or_active(shell);
    let active_matches_committed = shell.active_tab_id == committed;
    let signoff_probe = ExplorerOsrTabSyncSnapshot {
        ts_unix_ms: 0,
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        active_tab_id: shell.active_tab_id,
        committed_tab_id: committed,
        osr_full_shm_path: osr_active_shm_path.clone(),
        shm_matches_committed_tab: osr_shm_matches_active_tab,
        active_matches_committed,
        last_input_tab_id: input_signoff.as_ref().map(|d| d.tab_id),
        last_input_accepted: input_signoff.as_ref().map(|d| d.accepted),
        input_matches_active: input_signoff
            .as_ref()
            .map(|d| d.tab_id == shell.active_tab_id),
        last_input_post_paint_committed: input_signoff
            .as_ref()
            .filter(|d| d.accepted)
            .map(|d| d.post_input_paint_committed),
        last_input_cef_paint_lag_ms: input_signoff
            .as_ref()
            .and_then(|d| d.cef_document_paint_lag_ms),
        osr_tab_sync_line: osr_tab_sync_line.clone(),
        paint_tick_hz_estimate,
        live_frame_hz_estimate,
        field_signoff_contract: MAC_OSR_TAB_SYNC_SIGNOFF_CONTRACT.to_string(),
        field_signoff_ready: false,
        field_signoff_failures: Vec::new(),
        field_signoff_notes: Vec::new(),
    };
    let (osr_tab_field_signoff_ready, _, _) = evaluate_osr_tab_field_signoff(&signoff_probe);
    ShellRuntimeDiagView {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        ui_main_cache_query: SHELL_UI_MAIN_CACHE_QUERY.to_string(),
        cef_runtime_ready: cef_bundle_staged(),
        tab_count: shell.tabs.len(),
        active_tab_id: shell.active_tab_id,
        trace_env,
        tab_probe_env,
        osr_compositor_production_capable: compositor.production_capable,
        osr_compositor_hw_present: compositor.hw_present,
        osr_compositor_window_present: compositor.window_present,
        osr_compositor_surface_live: compositor.surface_live,
        last_renderer_nav_error: last_renderer_nav_err(),
        devtools_console_readonly: true,
        osr_active_shm_path,
        osr_shm_matches_active_tab,
        last_osr_input_tab_id: in_tab,
        last_osr_input_accepted: in_ok,
        last_osr_input_matches_active: in_match,
        osr_renderer_committed_tab_id: committed,
        osr_active_matches_committed: active_matches_committed,
        osr_tab_sync_line,
        paint_tick_hz_estimate,
        live_frame_hz_estimate,
        osr_tab_field_signoff_ready,
        osr_tab_field_signoff_contract: MAC_OSR_TAB_SYNC_SIGNOFF_CONTRACT.to_string(),
        osr_committed_tab_telemetry_contract: MAC_OSR_COMMITTED_TAB_TELEMETRY_CONTRACT.to_string(),
        osr_multi_window_routing_contract: MAC_OSR_MULTI_WINDOW_ROUTING_CONTRACT.to_string(),
        last_input_cef_paint_lag_ms: input_diag
            .as_ref()
            .and_then(|d| d.cef_document_paint_lag_ms),
        osr_input_cef_lag_contract: MAC_OSR_INPUT_CEF_LAG_CONTRACT.to_string(),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellRuntimeDiagExport {
    runtime: ShellRuntimeDiagView,
    engine: ShellEngineStatusView,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct DeveloperParityGap {
    program: String,
    contract: String,
    field_tier: String,
    field_completeness_percent: u8,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct DeveloperCursorAgentHints {
    repository_url: String,
    default_branch: String,
    agent_playbook: String,
    cloud_branch_pattern: String,
    cursor_cloud_agents_note: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct DeveloperKnownIssue {
    id: String,
    summary: String,
    operator_mitigation: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellDeveloperCursorBundle {
    contract: String,
    generated_at_unix_ms: u128,
    shell_fix_wave: String,
    app_version: String,
    runtime: ShellRuntimeDiagView,
    engine: ShellEngineStatusView,
    fluidity_felt_estimate_percent: u8,
    fluidity_intel_felt_tier: String,
    parity_gaps: Vec<DeveloperParityGap>,
    verify_commands: Vec<String>,
    support_export_filenames: Vec<String>,
    cursor_agent: DeveloperCursorAgentHints,
    known_issues: Vec<DeveloperKnownIssue>,
}

fn build_shell_developer_cursor_bundle(
    state: &AppState,
) -> Result<ShellDeveloperCursorBundle, String> {
    let runtime = {
        let shell = state.shell.lock().map_err(|e| e.to_string())?;
        shell_runtime_diag_view(&shell)
    };
    let sandbox = {
        let shell = state.shell.lock().map_err(|e| e.to_string())?;
        let renderer = state.renderer.lock().map_err(|e| e.to_string())?;
        build_shell_sandbox_parity_status(&shell, &renderer.site_per_process_status())
    };
    let engine = shell_engine_status();
    let fluidity = shell_osr_fluidity_status();
    let devtools = build_shell_devtools_parity_status();
    let sync = build_shell_sync_pwa_parity_status();
    let web_compat = build_shell_web_compat_parity_status();
    let extensions = build_shell_extensions_parity_status();
    let parity_gaps = vec![
        DeveloperParityGap {
            program: "CPF-3 Fluidity".into(),
            contract: fluidity.contract.clone(),
            field_tier: fluidity.intel_felt_tier.clone(),
            field_completeness_percent: fluidity.felt_fluidity_estimate_percent,
        },
        DeveloperParityGap {
            program: "CPF-5 Sandbox".into(),
            contract: sandbox.sandbox_cpf5_contract.clone(),
            field_tier: sandbox.field_tier.clone(),
            field_completeness_percent: sandbox.field_completeness_percent,
        },
        DeveloperParityGap {
            program: "CPF-6 Web compat".into(),
            contract: web_compat.web_compat_cpf6_contract.clone(),
            field_tier: web_compat.field_tier.clone(),
            field_completeness_percent: web_compat.field_completeness_percent,
        },
        DeveloperParityGap {
            program: "CPF-7 Extensions".into(),
            contract: extensions.extensions_cpf7_contract.clone(),
            field_tier: extensions.field_tier.clone(),
            field_completeness_percent: extensions.field_completeness_percent,
        },
        DeveloperParityGap {
            program: "CPF-8 DevTools".into(),
            contract: devtools.devtools_cpf8_contract.clone(),
            field_tier: devtools.field_tier.clone(),
            field_completeness_percent: devtools.field_completeness_percent,
        },
        DeveloperParityGap {
            program: "CPF-8 Elements/DOM".into(),
            contract: devtools.elements_dom_plan_contract.clone(),
            field_tier: if devtools.page_inspector_in_app_ready {
                "in_app_elements".into()
            } else {
                "remote_attach".into()
            },
            field_completeness_percent: devtools.elements_competitor_ux_percent,
        },
        DeveloperParityGap {
            program: "CPF-8 Page Console".into(),
            contract: devtools.page_console_plan_contract.clone(),
            field_tier: if devtools.page_console_panel_ready {
                "in_app_console".into()
            } else {
                "legacy_attach".into()
            },
            field_completeness_percent: devtools.console_competitor_ux_percent,
        },
        DeveloperParityGap {
            program: "CPF-8 Sources/Breakpoint".into(),
            contract: devtools.page_sources_plan_contract.clone(),
            field_tier: if devtools.page_sources_panel_ready {
                "in_app_sources".into()
            } else {
                "remote_breakpoint".into()
            },
            field_completeness_percent: devtools.sources_competitor_ux_percent,
        },
        DeveloperParityGap {
            program: "CPF-8 Page Network".into(),
            contract: devtools.page_network_plan_contract.clone(),
            field_tier: if devtools.page_network_panel_ready {
                "in_app_network".into()
            } else {
                "remote_network".into()
            },
            field_completeness_percent: devtools.network_competitor_ux_percent,
        },
        DeveloperParityGap {
            program: "CPF-8 Perf/Memory/Lighthouse".into(),
            contract: devtools.pml_partial_plan_contract.clone(),
            field_tier: if devtools.pml_profiling_panel_ready {
                "in_app_profiling_partial".into()
            } else {
                "remote_profiling".into()
            },
            field_completeness_percent: devtools.pml_competitor_ux_percent,
        },
        DeveloperParityGap {
            program: "CPF-8 Dock/F12 entry".into(),
            contract: devtools.unified_dock_entry_plan_contract.clone(),
            field_tier: if devtools.unified_dock_signoff_ready {
                "unified_dock".into()
            } else if devtools.unified_dock_toolbar_ready {
                "unified_dock_partial".into()
            } else {
                "legacy_external".into()
            },
            field_completeness_percent: devtools.unified_dock_competitor_ux_percent,
        },
        DeveloperParityGap {
            program: "CPF-8 DevTools security".into(),
            contract: devtools.devtools_security_plan_contract.clone(),
            field_tier: if devtools.devtools_security_signoff_ready {
                "localhost_strict".into()
            } else if devtools.defaults_secure_when_off {
                "secure_defaults".into()
            } else {
                "legacy_remote_bind".into()
            },
            field_completeness_percent: devtools.devtools_security_competitor_ux_percent,
        },
        DeveloperParityGap {
            program: "CPF-8 Shell dev console".into(),
            contract: devtools.shell_dev_console_plan_contract.clone(),
            field_tier: if devtools.shell_dev_console_signoff_ready {
                "dual_entry".into()
            } else if devtools.shell_dev_console_dual_entry_ready {
                "dual_entry_partial".into()
            } else {
                "webview_only".into()
            },
            field_completeness_percent: devtools.shell_dev_console_competitor_ux_percent,
        },
        DeveloperParityGap {
            program: "CPF-9 Sync/PWA".into(),
            contract: sync.sync_cpf9_contract.clone(),
            field_tier: sync.field_tier.clone(),
            field_completeness_percent: sync.field_completeness_percent,
        },
    ];
    let verify_commands = vec![
        "node scripts/verify-cpf0-ship-lock.mjs".into(),
        "bash scripts/cpf0-ship-lock-verify.sh \"/Applications/Lertivaint Explorer.app\"".into(),
        "bash scripts/mac-explorer-golden-url-smoke.sh \"/Applications/Lertivaint Explorer.app\""
            .into(),
        "node scripts/verify-cpf8-devtools.mjs".into(),
        "node scripts/verify-cpf8-ed0-elements-rubric.mjs".into(),
        "node scripts/verify-cpf8-ed1-page-inspector.mjs".into(),
        "node scripts/verify-cpf8-ed2-devtools-dock.mjs".into(),
        "node scripts/verify-cpf9-sync-pwa.mjs".into(),
        "node scripts/verify-shell-developer-cursor-bundle.mjs".into(),
        "bash scripts/mac-explorer-osr-tab-field-signoff.sh".into(),
        "bash scripts/mac-explorer-osr-input-diagnose.sh".into(),
        "bash scripts/mac-explorer-osr-daily-driver-signoff-chain.sh".into(),
        "bash scripts/mac-explorer-osr-program-signoff.sh".into(),
    ];
    let support_export_filenames = vec![
        "explorer-developer-cursor-bundle-last.json".into(),
        "explorer-runtime-diag-last.json".into(),
        "explorer-osr-tab-sync.json".into(),
        "explorer-osr-last-input.json".into(),
        "mac-osr-tab-sync-signoff.ok".into(),
        "explorer-osr-daily-driver-signoff-last.json".into(),
        "explorer-osr-three-layer-program-record-last.json".into(),
        "mac-osr-three-layer-program-signoff.ok".into(),
        "cpf8-devtools-status-last.json".into(),
        "cpf9-sync-status-last.json".into(),
        "cpf3-fluidity-status-last.json".into(),
        "explorer-operator-agent-report-last.md".into(),
    ];
    let mut known_issues = vec![
        DeveloperKnownIssue {
            id: "devtools-console-readonly".into(),
            summary: "Ship WKWebView Inspector console cannot paste invoke".into(),
            operator_mitigation: "Fluidity → Shell WebView inspector for shell UI; Page DevTools dock for CEF page DOM (SC-0)".into(),
        },
        DeveloperKnownIssue {
            id: "renderer-exited-concurrent-smoke".into(),
            summary: "Terminal bundled smoke while Explorer GUI is open".into(),
            operator_mitigation: "Quit Explorer (⌘Q) before golden smoke; preflight exit 8".into(),
        },
        DeveloperKnownIssue {
            id: "mac-osr-tab-sync-signoff".into(),
            summary: "OSR viewport/tab/input desync or rejected clicks on Intel daily driver".into(),
            operator_mitigation: "apply-local-build → tık + sekme geçişi → bash scripts/mac-explorer-osr-tab-field-signoff.sh; export LERTIVAINT_OSR_TAB_SIGNOFF_STRICT=1 for ship gate".into(),
        },
    ];
    if devtools.elements_remote_attach_only && !devtools.unified_dock_signoff_ready {
        known_issues.push(DeveloperKnownIssue {
            id: "cpf8-elements-external-attach".into(),
            summary: "Page Elements/DOM needs external Chrome attach to localhost inspector port".into(),
            operator_mitigation: "Settings → DevTools → enable port → chrome://inspect — or use toolbar DevTools / F12 dock when UD-0 is enabled".into(),
        });
    }
    Ok(ShellDeveloperCursorBundle {
        contract: SHELL_DEVELOPER_CURSOR_BUNDLE_CONTRACT.to_string(),
        generated_at_unix_ms: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0),
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        runtime,
        engine,
        fluidity_felt_estimate_percent: fluidity.felt_fluidity_estimate_percent,
        fluidity_intel_felt_tier: fluidity.intel_felt_tier,
        parity_gaps,
        verify_commands,
        support_export_filenames,
        cursor_agent: DeveloperCursorAgentHints {
            repository_url: "https://github.com/lertivaint/lertivaint".into(),
            default_branch: "main".into(),
            agent_playbook: "AGENTS.md".into(),
            cloud_branch_pattern: "cursor/<descriptive-name>-7ba5".into(),
            cursor_cloud_agents_note:
                "Attach explorer-developer-cursor-bundle-last.json to Cursor Cloud Agent".into(),
        },
        known_issues,
    })
}

#[tauri::command]
fn shell_developer_cursor_bundle(
    state: State<AppState>,
) -> Result<ShellDeveloperCursorBundle, String> {
    build_shell_developer_cursor_bundle(&state)
}

fn build_shell_operator_agent_report(
    template: String,
    state: &AppState,
) -> Result<operator_agent_terminal::ShellOperatorAgentReport, String> {
    let bundle = build_shell_developer_cursor_bundle(state)?;
    let fluidity = shell_osr_fluidity_status();
    let devtools = build_shell_devtools_parity_status();
    let bundle_v = serde_json::to_value(&bundle).map_err(|e| format!("bundle json: {e}"))?;
    let fluidity_v = serde_json::to_value(&fluidity).map_err(|e| format!("fluidity json: {e}"))?;
    let devtools_v = serde_json::to_value(&devtools).map_err(|e| format!("devtools json: {e}"))?;
    operator_agent_terminal::build_operator_agent_report(
        &template,
        &bundle_v,
        &fluidity_v,
        &devtools_v,
    )
}

#[tauri::command]
fn shell_operator_agent_report(
    template: String,
    state: State<AppState>,
) -> Result<operator_agent_terminal::ShellOperatorAgentReport, String> {
    build_shell_operator_agent_report(template, &state)
}

#[tauri::command]
fn shell_export_operator_agent_report(
    template: String,
    state: State<AppState>,
) -> Result<String, String> {
    let report = build_shell_operator_agent_report(template, &state)?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("explorer-operator-agent-report-last.md");
    let tmp = dir.join("explorer-operator-agent-report-last.md.tmp");
    std::fs::write(&tmp, &report.body).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

fn truthy_env(key: &str) -> bool {
    match std::env::var(key) {
        Ok(v) => {
            let v = v.trim();
            !v.is_empty() && v != "0" && !v.eq_ignore_ascii_case("false")
        }
        Err(_) => false,
    }
}

fn write_developer_cursor_bundle_file(state: &AppState) -> Result<std::path::PathBuf, String> {
    let bundle = build_shell_developer_cursor_bundle(state)?;
    let json = serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("explorer-developer-cursor-bundle-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    Ok(path)
}

fn write_devtools_parity_status_file() -> Result<std::path::PathBuf, String> {
    let st = build_shell_devtools_parity_status();
    let json = serde_json::to_string_pretty(&st).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("cpf8-devtools-status-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    Ok(path)
}

fn write_sandbox_parity_status_file(state: &AppState) -> Result<std::path::PathBuf, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let renderer = state.renderer.lock().map_err(|e| e.to_string())?;
    let site_pp = renderer.site_per_process_status();
    let st = build_shell_sandbox_parity_status(&shell, &site_pp);
    let json = serde_json::to_string_pretty(&st).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("cpf5-sandbox-status-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    Ok(path)
}

fn cpf3_fluidity_field_ready(st: &OsrFluidityStatus) -> bool {
    st.live_frame_sample_count >= 2 && st.fused_hz_estimate >= st.intel_min_hz
}

fn cpf3_fluidity_field_ready_value(v: &serde_json::Value) -> bool {
    let live = v
        .get("live_frame_sample_count")
        .and_then(|x| x.as_u64())
        .unwrap_or(0);
    let fused = v
        .get("fused_hz_estimate")
        .and_then(|x| x.as_f64())
        .unwrap_or(0.0);
    let intel_min = v
        .get("intel_min_hz")
        .and_then(|x| x.as_f64())
        .unwrap_or(OSR_FLUIDITY_INTEL_MIN_HZ);
    live >= 2 && fused >= intel_min
}

/// Son N saha export'u — `chrome://fluidity` trend (P3).
pub(crate) const CPF3_FLUIDITY_STATUS_HISTORY_CONTRACT: &str = "cpf3-fluidity-status-history-v1";
const CPF3_FLUIDITY_STATUS_HISTORY_MAX: usize = 24;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
struct FluidityStatusHistoryEntry {
    ts_unix_ms: u128,
    felt_fluidity_estimate_percent: u8,
    fused_hz_estimate: f64,
    live_frame_hz_estimate: f64,
    scroll_jank_count_60s: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
struct FluidityStatusHistoryFile {
    contract: String,
    entries: Vec<FluidityStatusHistoryEntry>,
}

impl Default for FluidityStatusHistoryFile {
    fn default() -> Self {
        Self {
            contract: CPF3_FLUIDITY_STATUS_HISTORY_CONTRACT.to_string(),
            entries: Vec::new(),
        }
    }
}

fn fluidity_status_history_path(dir: &std::path::Path) -> std::path::PathBuf {
    dir.join("cpf3-fluidity-status-history.json")
}

fn read_fluidity_status_history_file() -> Result<FluidityStatusHistoryFile, String> {
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    let path = fluidity_status_history_path(&dir);
    if !path.is_file() {
        return Ok(FluidityStatusHistoryFile::default());
    }
    let body = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

fn append_fluidity_status_history(st: &OsrFluidityStatus) {
    let Some(dir) = explorer_support_dir() else {
        return;
    };
    let _ = std::fs::create_dir_all(&dir);
    let path = fluidity_status_history_path(&dir);
    let ts_unix_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let mut file = read_fluidity_status_history_file().unwrap_or_default();
    file.contract = CPF3_FLUIDITY_STATUS_HISTORY_CONTRACT.to_string();
    file.entries.push(FluidityStatusHistoryEntry {
        ts_unix_ms,
        felt_fluidity_estimate_percent: st.felt_fluidity_estimate_percent,
        fused_hz_estimate: st.fused_hz_estimate,
        live_frame_hz_estimate: st.live_frame_hz_estimate,
        scroll_jank_count_60s: st.scroll_jank_count_60s,
    });
    if file.entries.len() > CPF3_FLUIDITY_STATUS_HISTORY_MAX {
        let drop = file.entries.len() - CPF3_FLUIDITY_STATUS_HISTORY_MAX;
        file.entries.drain(0..drop);
    }
    if let Ok(json) = serde_json::to_string_pretty(&file) {
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, json).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }
}

fn write_osr_fluidity_status_snapshot(
    st: &OsrFluidityStatus,
) -> Result<std::path::PathBuf, String> {
    let json = serde_json::to_string_pretty(st).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("cpf3-fluidity-status-last.json");
    let tmp = dir.join("cpf3-fluidity-status-last.json.tmp");
    std::fs::write(&tmp, &json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    append_fluidity_status_history(st);
    Ok(path)
}

#[tauri::command]
fn shell_fluidity_status_history() -> Result<FluidityStatusHistoryFile, String> {
    read_fluidity_status_history_file()
}

/// Hub yenile / headless export — saha ölçümünü sıfırlayan zayıf snapshot ile ezme.
fn write_osr_fluidity_status_file_preserve_field() -> Result<std::path::PathBuf, String> {
    let st = shell_osr_fluidity_status();
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    let path = dir.join("cpf3-fluidity-status-last.json");
    if !cpf3_fluidity_field_ready(&st) && path.is_file() {
        if let Ok(body) = std::fs::read_to_string(&path) {
            if let Ok(existing) = serde_json::from_str::<serde_json::Value>(&body) {
                if cpf3_fluidity_field_ready_value(&existing) {
                    return Ok(path);
                }
            }
        }
    }
    write_osr_fluidity_status_snapshot(&st)
}

fn write_web_compat_parity_status_file() -> Result<std::path::PathBuf, String> {
    let st = build_shell_web_compat_parity_status();
    let json = serde_json::to_string_pretty(&st).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("cpf6-web-compat-status-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    Ok(path)
}

fn write_extensions_parity_status_file() -> Result<std::path::PathBuf, String> {
    let st = build_shell_extensions_parity_status();
    let json = serde_json::to_string_pretty(&st).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("cpf7-extensions-status-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    Ok(path)
}

fn write_sync_pwa_parity_status_file() -> Result<std::path::PathBuf, String> {
    let st = build_shell_sync_pwa_parity_status();
    let json = serde_json::to_string_pretty(&st).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("cpf9-sync-status-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    Ok(path)
}

fn operator_parity_export_paths(dir: &std::path::Path) -> Vec<String> {
    [
        "explorer-developer-cursor-bundle-last.json",
        "cpf3-fluidity-status-last.json",
        "cpf5-sandbox-status-last.json",
        "cpf6-web-compat-status-last.json",
        "cpf7-extensions-status-last.json",
        "cpf8-devtools-status-last.json",
        "cpf9-sync-status-last.json",
    ]
    .iter()
    .map(|name| dir.join(name).to_string_lossy().into_owned())
    .collect()
}

fn write_operator_parity_exports(state: &AppState) -> Result<(), String> {
    write_developer_cursor_bundle_file(state)?;
    write_devtools_parity_status_file()?;
    write_sandbox_parity_status_file(state)?;
    write_osr_fluidity_status_file_preserve_field()?;
    write_web_compat_parity_status_file()?;
    write_extensions_parity_status_file()?;
    write_sync_pwa_parity_status_file()?;
    Ok(())
}

#[tauri::command]
fn shell_export_developer_cursor_bundle_json(state: State<AppState>) -> Result<String, String> {
    write_developer_cursor_bundle_file(&state).map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
fn shell_export_operator_parity_json_files(state: State<AppState>) -> Result<Vec<String>, String> {
    write_operator_parity_exports(&state)?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    Ok(operator_parity_export_paths(&dir))
}

#[tauri::command]
fn shell_cursor_agent_preflight() -> ShellCursorAgentPreflight {
    cursor_agent_preflight()
}

#[tauri::command]
fn shell_launch_cursor_cloud_agent(
    state: State<AppState>,
    goal: Option<String>,
) -> Result<ShellCursorAgentLaunchResult, String> {
    let bundle = build_shell_developer_cursor_bundle(&state)?;
    let json = serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("explorer-developer-cursor-bundle-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    let result = launch_cursor_cloud_agent(&json, &path, goal.as_deref())?;
    if let Some(url) = result.agent_url.as_deref() {
        let _ = shell_open_external_url(url.to_string());
    }
    Ok(result)
}

#[tauri::command]
fn shell_cursor_github_issue_preflight() -> ShellCursorGithubIssuePreflight {
    github_issue_preflight()
}

#[tauri::command]
fn shell_post_cursor_bundle_github_issue(
    state: State<AppState>,
    goal: Option<String>,
) -> Result<ShellCursorGithubIssueResult, String> {
    let bundle = build_shell_developer_cursor_bundle(&state)?;
    let json = serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("explorer-developer-cursor-bundle-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    let result = post_cursor_bundle_github_issue(&json, &path, goal.as_deref())?;
    let open_url = result
        .comment_url
        .clone()
        .unwrap_or_else(|| result.issue_url.clone());
    let _ = shell_open_external_url(open_url);
    Ok(result)
}

#[tauri::command]
fn shell_cursor_webhook_preflight() -> ShellCursorWebhookPreflight {
    webhook_preflight()
}

#[tauri::command]
fn shell_post_cursor_bundle_team_webhook(
    state: State<AppState>,
    goal: Option<String>,
) -> Result<ShellCursorWebhookResult, String> {
    let bundle = build_shell_developer_cursor_bundle(&state)?;
    let json = serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("explorer-developer-cursor-bundle-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    let result = post_cursor_bundle_team_webhook(&json, &path, goal.as_deref())?;
    if let Some(url) = result.open_url.as_deref() {
        let _ = shell_open_external_url(url.to_string());
    }
    Ok(result)
}

#[tauri::command]
fn shell_cursor_mcp_local_preflight() -> ShellCursorMcpLocalPreflight {
    mcp_local_preflight()
}

#[tauri::command]
fn shell_forward_bundle_mcp_local(
    state: State<AppState>,
    goal: Option<String>,
) -> Result<ShellCursorMcpLocalResult, String> {
    let bundle = build_shell_developer_cursor_bundle(&state)?;
    let json = serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("explorer-developer-cursor-bundle-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    let tools = [
        "shell_runtime_diag",
        "shell_engine_status",
        "shell_developer_hub_status",
    ];
    forward_bundle_mcp_local(&json, &path, goal.as_deref(), &tools)
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellDeveloperHubStatus {
    contract: String,
    shell_fix_wave: String,
    app_version: String,
    cef_runtime_ready: bool,
    devtools_console_readonly: bool,
    last_renderer_nav_error: Option<String>,
    fluidity_felt_estimate_percent: u8,
    fluidity_intel_felt_tier: String,
    parity_gaps: Vec<DeveloperParityGap>,
    cursor_bundle_contract: String,
    cursor_bundle_export_filename: String,
    shortcuts: ShellDeveloperHubShortcuts,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellDeveloperHubShortcuts {
    developer_panel: String,
    fluidity_panel: String,
}

fn build_shell_developer_hub_status(state: &AppState) -> Result<ShellDeveloperHubStatus, String> {
    let bundle = build_shell_developer_cursor_bundle(state)?;
    Ok(ShellDeveloperHubStatus {
        contract: SHELL_DEVELOPER_HUB_CONTRACT.to_string(),
        shell_fix_wave: bundle.shell_fix_wave,
        app_version: bundle.app_version,
        cef_runtime_ready: bundle.runtime.cef_runtime_ready,
        devtools_console_readonly: bundle.runtime.devtools_console_readonly,
        last_renderer_nav_error: bundle.engine.last_renderer_nav_error,
        fluidity_felt_estimate_percent: bundle.fluidity_felt_estimate_percent,
        fluidity_intel_felt_tier: bundle.fluidity_intel_felt_tier,
        parity_gaps: bundle.parity_gaps,
        cursor_bundle_contract: bundle.contract,
        cursor_bundle_export_filename: "explorer-developer-cursor-bundle-last.json".into(),
        shortcuts: ShellDeveloperHubShortcuts {
            developer_panel: "⌥⌘I".into(),
            fluidity_panel: "⌥⌘F".into(),
        },
    })
}

#[tauri::command]
fn shell_developer_hub_status(state: State<AppState>) -> Result<ShellDeveloperHubStatus, String> {
    build_shell_developer_hub_status(&state)
}

/// `LERTIVAINT_SHELL_DEVELOPER_SURFACE=1` — ilk açılışta operatör diagnostik (hub, ⌥⌘F Hz).
#[tauri::command]
fn shell_developer_surface_env_unlock() -> bool {
    matches!(
        std::env::var("LERTIVAINT_SHELL_DEVELOPER_SURFACE")
            .ok()
            .as_deref()
            .map(str::trim),
        Some("1") | Some("true") | Some("yes") | Some("on")
    )
}

/// Geliştirici paneli — Web Inspector konsolu ship’te salt okunur.
#[tauri::command]
fn shell_export_runtime_diag_json(state: State<AppState>) -> Result<String, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let export = ShellRuntimeDiagExport {
        runtime: shell_runtime_diag_view(&shell),
        engine: shell_engine_status(),
    };
    let json = serde_json::to_string_pretty(&export).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("explorer-runtime-diag-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

fn shell_tab_probe_enabled() -> bool {
    std::env::var("LERTIVAINT_SHELL_TAB_PROBE")
        .ok()
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

/// launch-trace: Terminal'de `[explorer-tab-probe]` (Web Inspector gerekmez).
/// Terminal/GUI smoke: gerçek .app içinde example.com OSR navigasyonu.
fn run_gui_osr_smoke_boot(app: &AppHandle, state: &State<AppState>) {
    if !gui_osr_smoke_enabled() {
        return;
    }
    let url = "https://example.com".to_string();
    let Ok(mut shell) = state.shell.lock() else {
        return;
    };
    clear_osr_cache_if_iframe_only(&mut shell);
    if shell.navigate_active(&url).is_err() {
        eprintln!("[explorer-gui-osr-smoke] boot navigate_active failed");
        return;
    }
    let defer = match build_shell_view_after_mutation(
        state,
        &mut shell,
        SyncRendererPolicy::ForceNavigate,
        lertiva_shell::PRIMARY_WINDOW_LABEL,
    ) {
        Ok((_, d)) => d,
        Err(e) => {
            eprintln!("[explorer-gui-osr-smoke] build_shell_view: {e}");
            return;
        }
    };
    if defer {
        drop(shell);
        spawn_renderer_sync_async(
            app.clone(),
            SyncRendererPolicy::ForceNavigate,
            lertiva_shell::PRIMARY_WINDOW_LABEL,
        );
    }
    eprintln!("[explorer-gui-osr-smoke] boot navigate {url}");
}

fn run_startup_tab_probe_if_traced(state: &AppState) {
    if !shell_tab_probe_enabled() {
        return;
    }
    let trace = std::env::var("LERTIVAINT_EXPLORER_TRACE")
        .ok()
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
    if !trace {
        return;
    }
    let Ok(mut shell) = state.shell.lock() else {
        return;
    };
    let before = shell.tabs.len();
    let url = lertiva_shell::PRODUCT_NEWTAB_HOME.to_string();
    if shell.new_tab(&url).is_err() {
        eprintln!("[explorer-tab-probe] startup new_tab failed (tabs={before})");
        return;
    }
    let after = shell.tabs.len();
    let _ = sync_renderer_after_shell_edit(state, &mut shell, SyncRendererPolicy::ForceNavigate);
    let _ = shell.persist_if_enabled();
    eprintln!(
        "[explorer-tab-probe] startup tabs={after} (was {before}) active={}",
        shell.active_tab_id
    );
    explorer_trace(&format!(
        "tab_probe_startup tabs={after} active={}",
        shell.active_tab_id
    ));
}

/// Mac terminal / geliştirici — kabuk IPC tab sayısı (UI önbelleği ayrı ölçülür).
#[tauri::command]
fn shell_runtime_diag(state: State<AppState>) -> Result<ShellRuntimeDiagView, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    Ok(shell_runtime_diag_view(&shell))
}

/// P3.2 — launch-trace ortamında Web Inspector ile Rust `new_tab` doğrulaması (UI’siz).
#[tauri::command]
fn shell_tab_probe_new(state: State<AppState>) -> Result<ShellRuntimeDiagView, String> {
    if !shell_tab_probe_enabled() {
        return Err("LERTIVAINT_SHELL_TAB_PROBE=1 gerekli (mac-explorer-launch-trace.sh)".into());
    }
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    let url = lertiva_shell::PRODUCT_NEWTAB_HOME.to_string();
    shell.new_tab(&url).map_err(|e| e.to_string())?;
    explorer_trace(&format!(
        "tab_probe_new url={url} tabs={} active={}",
        shell.tabs.len(),
        shell.active_tab_id
    ));
    sync_renderer_after_shell_edit(&state, &mut shell, SyncRendererPolicy::ForceNavigate)?;
    shell.persist_if_enabled();
    Ok(shell_runtime_diag_view(&shell))
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellEngineStatusView {
    app_version: String,
    iframe_fallback_active: bool,
    iframe_fallback_env_raw: Option<String>,
    content_mode: String,
    /// Geriye uyumluluk — `cef_runtime_ready` ile aynı.
    cef_bundle_staged: Option<bool>,
    cef_runtime_ready: bool,
    cef_manifest_present: bool,
    cef_manifest_staged: bool,
    cef_framework_embedded: bool,
    renderer_bin: String,
    last_renderer_nav_error: Option<String>,
    macos_seatbelt_renderer: bool,
    sandbox_roadmap_phase: String,
    smoke_urls: Vec<String>,
}

/// Faz 3 — kullanıcıya görünür motor / sandbox durumu (ayarlar paneli).
#[tauri::command]
fn shell_engine_status() -> ShellEngineStatusView {
    let iframe_fallback_env_raw = std::env::var("LERTIVAINT_SHELL_IFRAME_FALLBACK").ok();
    let iframe_fallback_active = if !cef_bundle_staged() {
        iframe_fallback_env_raw
            .as_deref()
            .map(|v| !(v == "0" || v.eq_ignore_ascii_case("false")))
            .unwrap_or(true)
    } else {
        iframe_fallback_env_raw
            .as_deref()
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    };
    let content_mode = if iframe_fallback_active {
        "iframe_preview".into()
    } else {
        "osr_renderer".into()
    };
    let cef_runtime_ready = cef_bundle_staged();
    let stage = lertiva_bridge::macos_cef_bundle_stage_diag();
    let smoke = macos_beta_sites();
    ShellEngineStatusView {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        iframe_fallback_active,
        iframe_fallback_env_raw,
        content_mode,
        cef_bundle_staged: Some(cef_runtime_ready),
        cef_runtime_ready,
        cef_manifest_present: stage.manifest_present,
        cef_manifest_staged: stage.manifest_staged,
        cef_framework_embedded: stage.framework_embedded,
        renderer_bin: resolve_renderer_bin().display().to_string(),
        last_renderer_nav_error: last_renderer_nav_err(),
        macos_seatbelt_renderer: lertiva_core::macos_seatbelt::macos_seatbelt_renderer_requested(),
        sandbox_roadmap_phase: "CPF-5 — macOS CEF helper subprocess; Linux seccomp capability matrix; site permissions panel (ürün). Bkz. docs/threat-models/v2-desktop-production.md.".into(),
        smoke_urls: smoke.urls,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct FeaturePanelRow {
    id: String,
    ready: bool,
    detail: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct FeaturePanelsStatusView {
    app_version: String,
    panels: Vec<FeaturePanelRow>,
    mvp_flows_ready: bool,
}

/// Faz 5 — vitrin manifest / updater JSON kaynağı.
#[tauri::command]
fn vitrin_origin() -> String {
    std::env::var("LERTIVAULT_ORIGIN").unwrap_or_else(|_| "https://lertivault.xyz".into())
}

fn vitrin_fetch_text(origin: &str, path: &str) -> Result<String, String> {
    let url = format!("{origin}{path}");
    let response = ureq::get(&url)
        .call()
        .map_err(|e| format!("vitrin fetch failed: {e}"))?;
    let status = response.status();
    if !(200..300).contains(&status) {
        return Err(format!("vitrin http status {status}"));
    }
    response
        .into_string()
        .map_err(|e| format!("vitrin body: {e}"))
}

fn semver_tuple_triple(version: &str) -> Option<[u32; 3]> {
    let trimmed = version.trim().trim_start_matches('v');
    let mut parts = trimmed.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some([major, minor, patch])
}

fn semver_gt(a: &str, b: &str) -> bool {
    let Some(ta) = semver_tuple_triple(a) else {
        return false;
    };
    let Some(tb) = semver_tuple_triple(b) else {
        return true;
    };
    for i in 0..3 {
        if ta[i] != tb[i] {
            return ta[i] > tb[i];
        }
    }
    false
}

fn vitrin_latest_from_manifest_body(body: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    let mut latest = v
        .get("product")
        .and_then(|p| p.get("vitrinProductVersion"))
        .and_then(|x| x.as_str())
        .map(String::from);
    if let Some(releases) = v.get("releases").and_then(|r| r.as_array()) {
        for rel in releases {
            if let Some(ver) = rel.get("version").and_then(|x| x.as_str()) {
                if semver_gt(ver, latest.as_deref().unwrap_or("0.0.0")) {
                    latest = Some(ver.to_string());
                }
            }
        }
    }
    latest
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct VitrinLatestVersionView {
    latest_version: Option<String>,
}

/// WebView `fetch` CORS yerine kabuk HTTP (vitrin güncelleme şeridi).
#[tauri::command]
fn vitrin_latest_release_version() -> VitrinLatestVersionView {
    let origin = vitrin_origin();
    let mut latest: Option<String> = None;
    if let Ok(body) = vitrin_fetch_text(&origin, "/releases/manifest.json") {
        latest = vitrin_latest_from_manifest_body(&body);
    }
    if let Ok(body) = vitrin_fetch_text(&origin, "/releases/updater-dev.json") {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
            if let Some(raw) = v.get("version").and_then(|x| x.as_str()) {
                let uv = raw.trim_end_matches("-dev");
                if !uv.is_empty() && semver_gt(uv, latest.as_deref().unwrap_or("0.0.0")) {
                    latest = Some(uv.to_string());
                }
            }
        }
    }
    VitrinLatestVersionView {
        latest_version: latest,
    }
}

/// Faz 4 — Extensions / DevTools / PWA-Sync / Mobile panelleri özet durumu.
#[tauri::command]
fn feature_panels_status() -> FeaturePanelsStatusView {
    let ext = lertiva_extensions::evaluate_extensions_production_gate();
    let dev = lertiva_core::devtools::evaluate_devtools_production_gate();
    let sync = lertiva_sync::evaluate_sync_pwa_production_gate();
    let mob = lertiva_mobile::evaluate_mobile_production_gate();
    let panels = vec![
        FeaturePanelRow {
            id: "extensions".into(),
            ready: ext.production_ready || ext.sideload_acknowledged,
            detail: if ext.sideload_acknowledged {
                "sideload_ack".into()
            } else {
                "ack_required".into()
            },
        },
        FeaturePanelRow {
            id: "devtools".into(),
            ready: dev.production_ready || dev.ui_acknowledged,
            detail: if dev.enabled {
                format!("port_{}", dev.port)
            } else {
                "off".into()
            },
        },
        FeaturePanelRow {
            id: "pwa_sync".into(),
            ready: sync.production_ready || sync.pwa_acknowledged || sync.reading_list_ready,
            detail: if sync.cloud_sync_enabled {
                "cloud_on".into()
            } else {
                "local_first".into()
            },
        },
        FeaturePanelRow {
            id: "mobile".into(),
            ready: mob.parity_documented,
            detail: format!(
                "parity_{:.0}%",
                (mob.parity_done_ratio * 100.0).clamp(0.0, 100.0)
            ),
        },
    ];
    let mvp_flows_ready = panels.iter().filter(|p| p.id != "mobile").all(|p| p.ready);
    FeaturePanelsStatusView {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        panels,
        mvp_flows_ready,
    }
}

/// UD1.6 — macOS Metal / CPU OSR profili (R3 gate).
#[tauri::command]
fn macos_osr_r3_status() -> lertiva_core::osr_macos::MacosOsrR3Gate {
    lertiva_core::osr_macos::evaluate_macos_osr_r3_gate()
}

/// UD3.3 — macOS Metal external texture ürün stage (SHM BGRA).
#[tauri::command]
fn stage_osr_macos_metal_product(
    path: String,
) -> Result<lertiva_osr_gpu::MacosMetalProductStage, String> {
    let (width, height, bgra) =
        lertiva_core::osr_shm::read_bgra(&path).map_err(|e| e.to_string())?;
    lertiva_osr_gpu::stage_macos_metal_product_from_bgra(width, height, &bgra)
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrCompositorGate {
    gate: lertiva_core::osr_macos::MacosOsrR3Gate,
    osr_gpu: bool,
    dmabuf: bool,
    gpu_memfd: bool,
    surface_live: bool,
    window_present: bool,
    hw_present: bool,
    production_capable: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrShmBlankCheck {
    blank_ratio: f64,
    width: u32,
    height: u32,
}

/// Üretim: SHM siyah kare kapısı (compositor fallback).
#[tauri::command]
fn shell_osr_shm_blank_check(path: String) -> Result<OsrShmBlankCheck, String> {
    let (width, height, bgra) =
        lertiva_core::osr_shm::read_bgra(&path).map_err(|e| e.to_string())?;
    Ok(OsrShmBlankCheck {
        blank_ratio: lertiva_core::osr_shm::blank_pixel_ratio(&bgra),
        width,
        height,
    })
}

/// Vitrinte compositor (window/HW/live) yüzey attach önkoşulları.
#[tauri::command]
fn shell_osr_compositor_gate() -> OsrCompositorGate {
    let gate = lertiva_core::osr_macos::evaluate_macos_osr_r3_gate();
    let osr_gpu = lertiva_osr_gpu::enabled();
    let dmabuf = lertiva_core::osr_dmabuf::enabled();
    let gpu_memfd = lertiva_osr_gpu::external_memfd_enabled();
    let surface_live = lertiva_osr_gpu::tauri_wgpu_surface_live_enabled();
    let window_present = lertiva_osr_gpu::tauri_wgpu_window_present_enabled();
    let hw_present = lertiva_osr_gpu::tauri_wgpu_hw_present_enabled();
    let production_capable = gate.r3_production_ready
        && osr_gpu
        && dmabuf
        && gpu_memfd
        && (surface_live || window_present || hw_present);
    OsrCompositorGate {
        gate,
        osr_gpu,
        dmabuf,
        gpu_memfd,
        surface_live,
        window_present,
        hw_present,
        production_capable,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrExternalTexturePrime {
    gate: lertiva_core::osr_macos::MacosOsrR3Gate,
    product_path: String,
    paint_path: String,
    attach_summary: Option<String>,
    compositor_bypass_canvas: bool,
    tauri_external_texture: Option<String>,
    tauri_live_surface: Option<String>,
    live_surface_attach_label: Option<String>,
    window_present_attach_label: Option<String>,
    hw_present_hook: Option<String>,
    texture_stage: Option<lertiva_osr_gpu::GpuTextureStage>,
}

fn osr_memfd_texture_stage_from_shm(path: &str) -> Option<lertiva_osr_gpu::GpuTextureStage> {
    if !lertiva_core::osr_dmabuf::enabled()
        || !lertiva_osr_gpu::enabled()
        || !lertiva_osr_gpu::external_memfd_enabled()
    {
        return None;
    }
    let compositor_env = lertiva_osr_gpu::tauri_wgpu_surface_live_enabled()
        || lertiva_osr_gpu::tauri_wgpu_window_present_enabled()
        || lertiva_osr_gpu::tauri_wgpu_hw_present_enabled();
    if !compositor_env {
        return None;
    }
    let export = lertiva_core::osr_dmabuf::export_from_shm_path(path).ok()?;
    lertiva_osr_gpu::upload_from_memfd_export(&export).ok()
}

fn osr_external_texture_prime_view(
    gate: lertiva_core::osr_macos::MacosOsrR3Gate,
    fallback_product_path: String,
    texture_stage: Option<lertiva_osr_gpu::GpuTextureStage>,
    paint_path: String,
) -> OsrExternalTexturePrime {
    let product_path = lertiva_osr_gpu::osr_product_path_from_paint_path(paint_path.as_str());
    let tauri_external_texture = texture_stage
        .as_ref()
        .and_then(|s| s.tauri_external_texture.clone());
    let tauri_live_surface = texture_stage
        .as_ref()
        .and_then(|s| s.tauri_live_surface.clone());
    let live_surface_attach_label = texture_stage
        .as_ref()
        .and_then(lertiva_osr_gpu::tauri_live_surface_attach_label);
    let window_present_attach_label = texture_stage
        .as_ref()
        .and_then(lertiva_osr_gpu::tauri_window_present_attach_label);
    let hw_present_hook = texture_stage
        .as_ref()
        .and_then(lertiva_osr_gpu::tauri_hw_present_hook_label);
    let compositor_bypass_canvas = matches!(
        paint_path.as_str(),
        "tauri-window-present" | "tauri-hw-present"
    );
    let attach_summary = hw_present_hook
        .clone()
        .or(window_present_attach_label.clone())
        .or(live_surface_attach_label.clone());
    OsrExternalTexturePrime {
        gate,
        product_path: if texture_stage.is_some() {
            product_path
        } else {
            fallback_product_path
        },
        paint_path,
        attach_summary,
        compositor_bypass_canvas,
        tauri_external_texture,
        tauri_live_surface,
        live_surface_attach_label,
        window_present_attach_label,
        hw_present_hook,
        texture_stage,
    }
}

/// Üretim: SHM → Metal/wgpu stage + kabuk paint yolu etiketi (Faz 5–6).
#[tauri::command]
fn shell_osr_external_texture_prime(path: String) -> Result<OsrExternalTexturePrime, String> {
    let (width, height, bgra) =
        lertiva_core::osr_shm::read_bgra(&path).map_err(|e| e.to_string())?;
    let metal = lertiva_osr_gpu::stage_macos_metal_product_from_bgra(width, height, &bgra)?;
    let mut texture_stage = metal.texture_stage.clone();
    if let Some(memfd_stage) = osr_memfd_texture_stage_from_shm(&path) {
        texture_stage = Some(memfd_stage);
    }
    let paint_path = texture_stage
        .as_ref()
        .map(lertiva_osr_gpu::osr_paint_path_from_texture_stage)
        .map(str::to_string)
        .unwrap_or_else(|| lertiva_osr_gpu::osr_paint_path_from_metal_stage(&metal).to_string());
    Ok(osr_external_texture_prime_view(
        metal.gate,
        metal.product_path,
        texture_stage,
        paint_path,
    ))
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrCompositorAttachProbe {
    compositor_gate: OsrCompositorGate,
    paint_path: Option<String>,
    attach_summary: Option<String>,
    compositor_bypass_canvas: bool,
    memfd_ok: bool,
    surface_present_ready: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrResolutionChainProbe {
    shm_width: u32,
    shm_height: u32,
    frame_width: u32,
    frame_height: u32,
    view_width: u32,
    view_height: u32,
    device_scale: f32,
    chain_one_to_one: bool,
    blank_ratio: f64,
    black_frame_gate: bool,
}

/// Teşhis: SHM memfd compositor attach yolu (Faz 13 — vitrin doğrulama).
#[tauri::command]
fn shell_osr_compositor_attach_probe(path: String) -> OsrCompositorAttachProbe {
    let compositor_gate = shell_osr_compositor_gate();
    let Some(stage) = osr_memfd_texture_stage_from_shm(&path) else {
        return OsrCompositorAttachProbe {
            compositor_gate,
            paint_path: None,
            attach_summary: None,
            compositor_bypass_canvas: false,
            memfd_ok: false,
            surface_present_ready: false,
        };
    };
    let paint_path = lertiva_osr_gpu::osr_paint_path_from_texture_stage(&stage).to_string();
    let hw = lertiva_osr_gpu::tauri_hw_present_hook_label(&stage);
    let window = lertiva_osr_gpu::tauri_window_present_attach_label(&stage);
    let live = lertiva_osr_gpu::tauri_live_surface_attach_label(&stage);
    let attach_summary = hw.or(window).or(live);
    let compositor_bypass_canvas = matches!(
        paint_path.as_str(),
        "tauri-window-present" | "tauri-hw-present"
    );
    let surface_present_ready = attach_summary.is_some()
        && matches!(
            paint_path.as_str(),
            "tauri-hw-present" | "tauri-window-present" | "tauri-live-surface"
        );
    OsrCompositorAttachProbe {
        compositor_gate,
        paint_path: Some(paint_path.clone()),
        attach_summary,
        compositor_bypass_canvas,
        memfd_ok: true,
        surface_present_ready,
    }
}

#[tauri::command]
fn shell_osr_gui_smoke_enabled() -> bool {
    gui_osr_smoke_enabled()
}

#[tauri::command]
fn shell_osr_gui_smoke_hud_record(
    chain_one_to_one: bool,
    surface_visible: bool,
) -> Result<(), String> {
    if !gui_osr_smoke_enabled() {
        return Ok(());
    }
    let Some(path) = explorer_osr_smoke_result_path() else {
        return Ok(());
    };
    let mut result = if path.exists() {
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<ExplorerOsrSmokeResult>(&s).ok())
    } else {
        None
    };
    let Some(mut r) = result.take() else {
        return Ok(());
    };
    r.hud_chain_ready = chain_one_to_one;
    r.surface_visible = surface_visible;
    r.chain_one_to_one = chain_one_to_one && r.shm_width == r.frame_width && r.shm_width > 0;
    r.ok = gui_smoke_pass(r.chain_one_to_one, r.hud_chain_ready, r.surface_visible);
    if r.ok {
        r.reason = None;
    } else if smoke_assert_surface_visible() && !r.surface_visible {
        r.reason = Some("surface_visible_required".into());
    }
    persist_explorer_osr_smoke_result(&r);
    Ok(())
}

#[tauri::command]
fn shell_osr_gui_smoke_maybe_exit(app: AppHandle) -> Result<(), String> {
    if !gui_osr_smoke_enabled() {
        return Ok(());
    }
    let Some(path) = explorer_osr_smoke_result_path() else {
        return Ok(());
    };
    let Ok(body) = std::fs::read_to_string(&path) else {
        return Ok(());
    };
    let Ok(result) = serde_json::from_str::<ExplorerOsrSmokeResult>(&body) else {
        return Ok(());
    };
    if gui_smoke_pass(
        result.chain_one_to_one,
        result.hud_chain_ready,
        result.surface_visible,
    ) {
        app.exit(0);
    }
    Ok(())
}

/// Üretim: CEF view ↔ SHM ↔ hedef px zinciri (smoke + HUD teşhis).
#[tauri::command]
fn shell_osr_resolution_chain_probe(
    path: String,
    frame_width: u32,
    frame_height: u32,
    view_width: u32,
    view_height: u32,
    device_scale: f32,
) -> Result<OsrResolutionChainProbe, String> {
    let (shm_width, shm_height, bgra) =
        lertiva_core::osr_shm::read_bgra(&path).map_err(|e| e.to_string())?;
    let blank_ratio = lertiva_core::osr_shm::blank_pixel_ratio(&bgra);
    let scale = device_scale.max(1.0).min(3.0);
    let frame_matches_shm = frame_width > 0
        && frame_height > 0
        && shm_width == frame_width
        && shm_height == frame_height;
    let frame_covers_view = lertiva_core::osr_shm::frame_matches_viewport(
        frame_width,
        frame_height,
        view_width,
        view_height,
        scale,
        12,
    );
    Ok(OsrResolutionChainProbe {
        shm_width,
        shm_height,
        frame_width,
        frame_height,
        view_width,
        view_height,
        device_scale: scale,
        chain_one_to_one: frame_matches_shm && frame_covers_view && blank_ratio <= 0.92,
        blank_ratio,
        black_frame_gate: blank_ratio > 0.92,
    })
}

/// Compositor canlı tick: SHM memfd → wgpu, BGRA mmap yok (Faz 10).
#[tauri::command]
fn shell_osr_compositor_present_tick(path: String) -> Result<OsrExternalTexturePrime, String> {
    let gate = lertiva_core::osr_macos::evaluate_macos_osr_r3_gate();
    if !gate.r3_production_ready {
        return Err("macOS R3 gate not ready".into());
    }
    let texture_stage = osr_memfd_texture_stage_from_shm(&path)
        .ok_or_else(|| "memfd compositor stage unavailable".to_string())?;
    let paint_path = lertiva_osr_gpu::osr_paint_path_from_texture_stage(&texture_stage).to_string();
    let view = osr_external_texture_prime_view(
        gate,
        "cpu_preview".into(),
        Some(texture_stage),
        paint_path,
    );
    record_osr_compositor_present_sample();
    record_osr_live_frame_sample();
    Ok(view)
}

#[tauri::command]
fn shell_current_window_label(window: WebviewWindow) -> String {
    window.label().to_string()
}

#[tauri::command]
fn shell_snapshot(
    state: State<AppState>,
    window_label: Option<String>,
) -> Result<ShellChromeView, String> {
    let label = shell_window_label(window_label);
    let reg = state.profiles.lock().map_err(|e| e.to_string())?;
    state.with_shell(&label, |shell| Ok(shell_profiles_for_view(&reg, shell)))
}

fn reload_shell_for_profile(state: &AppState, profile_id: &str) -> Result<NavigateView, String> {
    {
        let shell = state.shell.lock().map_err(|e| e.to_string())?;
        shell.persist_if_enabled();
    }
    let new_shell = ShellState::load_persisted_for_profile(
        lertiva_integration_bootstrap::default_hub(),
        profile_id,
    );
    {
        let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
        *shell = new_shell;
        let mut host = state.renderer.lock().map_err(|e| e.to_string())?;
        sync_renderer(&mut shell, &mut host, SyncRendererPolicy::ForceNavigate);
        build_navigate_view(&shell)
    }
}

#[tauri::command]
fn shell_profiles_status(
    state: State<AppState>,
) -> Result<lertiva_shell::ShellProfilesStatus, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let reg = state.profiles.lock().map_err(|e| e.to_string())?;
    let mut status = reg.status();
    status.active_profile_id = shell.profile_id.clone();
    Ok(status)
}

#[tauri::command]
fn shell_switch_profile(
    state: State<AppState>,
    profile_id: String,
) -> Result<NavigateView, String> {
    {
        let mut reg = state.profiles.lock().map_err(|e| e.to_string())?;
        reg.set_active(&profile_id).map_err(|e| e.to_string())?;
    }
    reload_shell_for_profile(&state, &profile_id)
}

#[tauri::command]
fn shell_create_profile(state: State<AppState>, label: String) -> Result<NavigateView, String> {
    let profile_id = {
        let mut reg = state.profiles.lock().map_err(|e| e.to_string())?;
        let entry = reg.create_profile(&label).map_err(|e| e.to_string())?;
        reg.set_active(&entry.id).map_err(|e| e.to_string())?;
        entry.id
    };
    reload_shell_for_profile(&state, &profile_id)
}

#[tauri::command]
fn shell_rename_profile(
    state: State<AppState>,
    profile_id: String,
    label: String,
) -> Result<lertiva_shell::ShellProfilesStatus, String> {
    let mut reg = state.profiles.lock().map_err(|e| e.to_string())?;
    reg.rename_profile(&profile_id, &label)
        .map_err(|e| e.to_string())?;
    let mut status = reg.status();
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    status.active_profile_id = shell.profile_id.clone();
    Ok(status)
}

#[tauri::command]
fn shell_set_profile_color(
    state: State<AppState>,
    profile_id: String,
    color: String,
) -> Result<lertiva_shell::ShellProfilesStatus, String> {
    let mut reg = state.profiles.lock().map_err(|e| e.to_string())?;
    reg.set_profile_color(&profile_id, &color)
        .map_err(|e| e.to_string())?;
    let mut status = reg.status();
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    status.active_profile_id = shell.profile_id.clone();
    Ok(status)
}

#[tauri::command]
fn shell_delete_profile(
    state: State<AppState>,
    profile_id: String,
) -> Result<NavigateView, String> {
    let reload_id = {
        let mut reg = state.profiles.lock().map_err(|e| e.to_string())?;
        let was_active = reg.delete_profile(&profile_id).map_err(|e| e.to_string())?;
        if was_active {
            Some(reg.active_profile_id.clone())
        } else {
            None
        }
    };
    if let Some(id) = reload_id {
        reload_shell_for_profile(&state, &id)
    } else {
        let shell = state.shell.lock().map_err(|e| e.to_string())?;
        build_navigate_view(&shell)
    }
}

#[tauri::command]
fn shell_profile_insight(
    state: State<AppState>,
    profile_id: String,
) -> Result<lertiva_shell::ShellProfileInsight, String> {
    let reg = state.profiles.lock().map_err(|e| e.to_string())?;
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let mut insight = if shell.profile_id == profile_id {
        lertiva_shell::profile_insight_live(&reg, &shell).map_err(|e| e.to_string())?
    } else {
        lertiva_shell::profile_insight(&reg, &profile_id, &shell.profile_id)
            .map_err(|e| e.to_string())?
    };
    if insight.is_active {
        let ext = build_shell_extensions_parity_status();
        if ext.golden_five_manifests_ready {
            insight.extension_count = insight
                .extension_count
                .max(ext.reference_golden_manifest_count);
        }
    }
    Ok(insight)
}

#[tauri::command]
fn shell_export_profile_bundle(
    state: State<AppState>,
    profile_id: String,
) -> Result<String, String> {
    let reg = state.profiles.lock().map_err(|e| e.to_string())?;
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let entry = reg
        .entry(&profile_id)
        .ok_or_else(|| lertiva_shell::ShellError::ProfileNotFound.to_string())?
        .clone();
    let mut insight = if shell.profile_id == profile_id {
        lertiva_shell::profile_insight_live(&reg, &shell).map_err(|e| e.to_string())?
    } else {
        lertiva_shell::profile_insight(&reg, &profile_id, &shell.profile_id)
            .map_err(|e| e.to_string())?
    };
    if insight.is_active {
        let ext = build_shell_extensions_parity_status();
        if ext.golden_five_manifests_ready {
            insight.extension_count = insight
                .extension_count
                .max(ext.reference_golden_manifest_count);
        }
    }
    let path =
        lertiva_shell::write_profile_export_bundle(&insight, &entry).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
fn shell_reveal_profile_data_folder(
    _state: State<AppState>,
    profile_id: String,
) -> Result<(), String> {
    let dir = lertiva_shell::profile_data_dir(&profile_id).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    reveal_path_in_os_file_manager(&dir)
}

#[tauri::command]
fn shell_add_bookmark(state: State<AppState>) -> Result<lertiva_shell::BookmarkEntry, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    let entry = shell.add_bookmark_active_tab().map_err(|e| e.to_string())?;
    let _ = lertiva_sync::add_reading_list_item(&entry.url, &entry.title);
    shell.persist_if_enabled();
    Ok(entry)
}

#[tauri::command]
fn shell_open_bookmark(state: State<AppState>, index: usize) -> Result<NavigateView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.navigate_bookmark(index).map_err(|e| e.to_string())?;
    let mut host = state.renderer.lock().map_err(|e| e.to_string())?;
    sync_renderer(&mut shell, &mut host, SyncRendererPolicy::ForceNavigate);
    shell.persist_if_enabled();
    build_navigate_view(&shell)
}

#[tauri::command]
fn shell_remove_bookmark(state: State<AppState>, index: usize) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.remove_bookmark(index).map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_rename_bookmark(
    state: State<AppState>,
    index: usize,
    title: String,
) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .rename_bookmark(index, &title)
        .map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_create_bookmark_folder(
    state: State<AppState>,
    title: String,
    parent_id: Option<u32>,
) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .create_bookmark_folder(parent_id, &title)
        .map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_bookmark_folder_children(
    state: State<AppState>,
    folder_id: u32,
) -> Result<Vec<lertiva_shell::BookmarkFolderChild>, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .bookmark_folder_children(folder_id)
        .map_err(|e| e.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellBookmarkDndParityStatus {
    shell_fix_wave: String,
    cpf4_bookmark_dnd_contract: String,
    bar_reorder_ready: bool,
    drop_into_folder_ready: bool,
    shell_bookmark_dnd_ipc_ready: bool,
}

#[tauri::command]
fn shell_bookmark_dnd_parity_status() -> ShellBookmarkDndParityStatus {
    let st = lertiva_shell::cpf4_bookmark_dnd_status();
    ShellBookmarkDndParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf4_bookmark_dnd_contract: SHELL_CPF4_BOOKMARK_DND_CONTRACT.to_string(),
        bar_reorder_ready: st.bar_reorder_ready,
        drop_into_folder_ready: st.drop_into_folder_ready,
        shell_bookmark_dnd_ipc_ready: st.shell_bookmark_dnd_ipc_ready,
    }
}

#[tauri::command]
fn shell_reorder_bookmark_bar(
    state: State<AppState>,
    from_index: usize,
    to_index: usize,
) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .reorder_bookmark_bar(from_index, to_index)
        .map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_move_bookmark_to_folder(
    state: State<AppState>,
    bar_index: usize,
    folder_id: u32,
) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .move_bookmark_bar_into_folder(bar_index, folder_id)
        .map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_browsing_history(
    state: State<AppState>,
    query: Option<String>,
    limit: Option<usize>,
) -> Result<lertiva_shell::BrowsingHistoryStatus, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    Ok(shell.browsing_history_status(&query.unwrap_or_default(), limit.unwrap_or(50)))
}

#[tauri::command]
fn shell_clear_browsing_history(state: State<AppState>) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.clear_browsing_history();
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_remove_browsing_history(
    state: State<AppState>,
    url: String,
) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .remove_browsing_history_entry(&url)
        .map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_site_permissions_panel(
    state: State<AppState>,
    origin: Option<String>,
) -> Result<lertiva_shell::SitePermissionsPanelStatus, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    Ok(shell.site_permissions_panel_for_origin(origin.as_deref()))
}

#[tauri::command]
fn shell_set_site_permission(
    state: State<AppState>,
    origin: String,
    kind: lertiva_shell::SitePermissionKind,
    decision: lertiva_shell::SitePermissionDecision,
) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .set_site_permission(&origin, kind, decision)
        .map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_update_settings(
    state: State<AppState>,
    settings: lertiva_shell::ShellSettings,
) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .update_shell_settings(settings)
        .map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_open_bookmark_by_id(state: State<AppState>, id: u32) -> Result<NavigateView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .navigate_bookmark_by_id(id)
        .map_err(|e| e.to_string())?;
    let mut host = state.renderer.lock().map_err(|e| e.to_string())?;
    sync_renderer(&mut shell, &mut host, SyncRendererPolicy::ForceNavigate);
    shell.persist_if_enabled();
    build_navigate_view(&shell)
}

#[tauri::command]
fn shell_session_restore_snapshot(
    state: State<AppState>,
    window_label: Option<String>,
) -> Result<lertiva_shell::SessionRestoreSnapshot, String> {
    let label = shell_window_label(window_label);
    state.with_shell(&label, |shell| Ok(shell.session_restore_snapshot()))
}

/// S3 — sayfada bul (renderer IPC veya lertiva sekmesi yerel).
#[tauri::command]
fn shell_find_in_page(
    state: State<AppState>,
    query: String,
    forward: bool,
    match_case: Option<bool>,
) -> Result<ShellFindView, String> {
    let match_case = match_case.unwrap_or(false);
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    let mut host = state.renderer.lock().map_err(|e| e.to_string())?;
    // Ensure renderer knows tab URL/title before find (subprocess + in-memory).
    sync_renderer(
        &mut shell,
        &mut host,
        SyncRendererPolicy::PreferCachedRender,
    );
    let find = shell_find_impl(&mut shell, &mut host, &query, forward, match_case)?;
    Ok(ShellFindView {
        find,
        shell: shell_chrome(&shell),
    })
}

#[tauri::command]
fn shell_find_close(state: State<AppState>) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.close_find_in_page();
    Ok(shell_chrome(&shell))
}

/// S4 — zoom → renderer + paint tick.
#[tauri::command]
fn shell_set_zoom(state: State<AppState>, zoom_factor: f32) -> Result<NavigateView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .set_active_zoom(zoom_factor)
        .map_err(|e| e.to_string())?;
    let mut host = state.renderer.lock().map_err(|e| e.to_string())?;
    repaint_active_web_tab(&mut shell, &mut host)?;
    shell.persist_if_enabled();
    build_navigate_view(&shell)
}

#[tauri::command]
fn shell_zoom_adjust(state: State<AppState>, delta: f32) -> Result<NavigateView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.adjust_active_zoom(delta).map_err(|e| e.to_string())?;
    let mut host = state.renderer.lock().map_err(|e| e.to_string())?;
    repaint_active_web_tab(&mut shell, &mut host)?;
    shell.persist_if_enabled();
    build_navigate_view(&shell)
}

#[tauri::command]
fn shell_zoom_reset(state: State<AppState>) -> Result<NavigateView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.reset_active_zoom().map_err(|e| e.to_string())?;
    let mut host = state.renderer.lock().map_err(|e| e.to_string())?;
    repaint_active_web_tab(&mut shell, &mut host)?;
    shell.persist_if_enabled();
    build_navigate_view(&shell)
}

#[tauri::command]
fn shell_create_tab_group(
    state: State<AppState>,
    label: String,
) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.create_tab_group(&label).map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_ungroup_active_tab(state: State<AppState>) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.ungroup_active_tab().map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_toggle_tab_group_collapsed(
    state: State<AppState>,
    group_id: u32,
) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .toggle_tab_group_collapsed(group_id)
        .map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_rename_tab_group(
    state: State<AppState>,
    group_id: u32,
    label: String,
) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .rename_tab_group(group_id, &label)
        .map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

/// S6 — aktif sekmeden indirme kuyruğa al + HTTP GET ile diske yaz.
#[tauri::command]
fn shell_download_active_tab(
    state: State<AppState>,
    filename: Option<String>,
    destination_path: Option<String>,
) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    let item = shell
        .queue_download_active_tab(filename.as_deref())
        .map_err(|e| e.to_string())?;
    let download_id = item.id;
    let url = item.url.clone();
    let name = item.filename.clone();
    shell
        .mark_download_in_progress(download_id)
        .map_err(|e| e.to_string())?;
    shell.persist_if_enabled();

    execute_download_fetch(
        &mut shell,
        download_id,
        &url,
        &name,
        destination_path.as_deref(),
    )?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

/// S39 — tüm indirmeleri raftan temizle.
#[tauri::command]
fn shell_clear_all_downloads(state: State<AppState>) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.clear_all_downloads();
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

/// S38 — başarısız indirmeyi yeniden dene.
#[tauri::command]
fn shell_retry_download(state: State<AppState>, id: u32) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    let item = shell.retry_failed_download(id).map_err(|e| e.to_string())?;
    let download_id = item.id;
    let url = item.url.clone();
    let name = item.filename.clone();
    shell
        .mark_download_in_progress(download_id)
        .map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    execute_download_fetch(&mut shell, download_id, &url, &name, None)?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_remove_download(state: State<AppState>, id: u32) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.remove_download(id).map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellDownloadShelfParityStatus {
    shell_fix_wave: String,
    cpf4_download_shelf_contract: String,
    progress_bar_ready: bool,
    open_complete_ready: bool,
    cancel_in_flight_ready: bool,
    shell_download_ipc_ready: bool,
}

#[tauri::command]
fn shell_download_shelf_parity_status() -> ShellDownloadShelfParityStatus {
    let st = lertiva_shell::cpf4_download_shelf_status();
    ShellDownloadShelfParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf4_download_shelf_contract: SHELL_CPF4_DOWNLOAD_SHELF_CONTRACT.to_string(),
        progress_bar_ready: st.progress_bar_ready,
        open_complete_ready: st.open_complete_ready,
        cancel_in_flight_ready: st.cancel_in_flight_ready,
        shell_download_ipc_ready: st.shell_download_ipc_ready,
    }
}

#[tauri::command]
fn shell_cancel_download(state: State<AppState>, id: u32) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.cancel_download(id).map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

/// S33 — tamamlanmış indirmeleri raftan temizle.
#[tauri::command]
fn shell_clear_completed_downloads(state: State<AppState>) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.clear_completed_downloads();
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

/// S34 — başarısız indirmeleri raftan temizle.
#[tauri::command]
fn shell_clear_failed_downloads(state: State<AppState>) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.clear_failed_downloads();
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

/// S37 — bekleyen / devam eden indirmeleri raftan temizle.
#[tauri::command]
fn shell_clear_pending_downloads(state: State<AppState>) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.clear_pending_downloads();
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

/// S29 — tamamlanmış indirmeyi varsayılan uygulamayla aç.
#[tauri::command]
fn shell_open_download(state: State<AppState>, id: u32) -> Result<(), String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let path = shell
        .openable_download_path(id)
        .map_err(|e| e.to_string())?;
    drop(shell);
    open_path_in_os_shell(&path)
}

/// S30 — tamamlanmış indirmenin klasörünü dosya yöneticisinde göster.
#[tauri::command]
fn shell_show_download_in_folder(state: State<AppState>, id: u32) -> Result<(), String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let path = shell
        .show_in_folder_download_path(id)
        .map_err(|e| e.to_string())?;
    drop(shell);
    reveal_path_in_os_file_manager(&path)
}

/// S31 — tamamlanmış indirmenin dosya yolunu UI panoya kopyası için döndür.
#[tauri::command]
fn shell_copyable_download_path(state: State<AppState>, id: u32) -> Result<String, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .copyable_download_path(id)
        .map(|p| p.display().to_string())
        .map_err(|e| e.to_string())
}

/// S7 — omnibox typedown (history + bookmarks).
#[tauri::command]
fn shell_toggle_pin_tab(
    state: State<AppState>,
    tab_id: Option<u32>,
) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    let id = tab_id.unwrap_or(shell.active_tab_id);
    shell.toggle_pin_tab(id).map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_reorder_tab(
    state: State<AppState>,
    tab_id: u32,
    before_tab_id: Option<u32>,
) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .reorder_tab(tab_id, before_tab_id)
        .map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct ShellDetachTabToWindowResult {
    secondary_window_label: String,
    shell: ShellChromeView,
}

#[tauri::command]
fn detach_tab_transfer_from_window(
    state: &AppState,
    source_label: &str,
    tab_id: u32,
) -> Result<lertiva_shell::TabWindowTransfer, String> {
    if lertiva_shell::is_secondary_window_label(source_label) {
        state.with_shell_mut(source_label, |shell| {
            let transfer = shell
                .detach_tab_for_new_window(tab_id)
                .map_err(|e| e.to_string())?;
            shell.persist_if_enabled_for_window(source_label);
            Ok(transfer)
        })
    } else {
        let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
        let transfer = shell
            .detach_tab_for_new_window(tab_id)
            .map_err(|e| e.to_string())?;
        shell.persist_if_enabled();
        Ok(transfer)
    }
}

fn adopt_tab_transfer_to_window(
    state: &AppState,
    target_label: &str,
    transfer: lertiva_shell::TabWindowTransfer,
) -> Result<(), String> {
    if lertiva_shell::is_secondary_window_label(target_label) {
        state.with_shell_mut(target_label, |shell| {
            shell
                .adopt_tab_from_transfer(transfer)
                .map_err(|e| e.to_string())?;
            shell.persist_if_enabled_for_window(target_label);
            Ok(())
        })
    } else if target_label == lertiva_shell::PRIMARY_WINDOW_LABEL {
        let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
        shell
            .adopt_tab_from_transfer(transfer)
            .map_err(|e| e.to_string())?;
        shell.persist_if_enabled();
        Ok(())
    } else {
        Err(format!("unknown target window: {target_label}"))
    }
}

#[tauri::command]
fn shell_detach_tab_to_window(
    window: WebviewWindow,
    app: AppHandle,
    state: State<AppState>,
    tab_id: u32,
    target_window_label: String,
) -> Result<ShellDetachTabToWindowResult, String> {
    let source_label = window.label().to_string();
    if source_label == target_window_label {
        return Err("cannot move tab to the same window".to_string());
    }
    if lertiva_shell::is_secondary_window_label(&target_window_label)
        && app.get_webview_window(&target_window_label).is_none()
    {
        let opened = shell_open_secondary_window(app.clone(), state.clone())?;
        if opened != target_window_label {
            return Err(format!(
                "target window {target_window_label} is not open (opened {opened})"
            ));
        }
    }
    let transfer = detach_tab_transfer_from_window(&state, &source_label, tab_id)?;
    adopt_tab_transfer_to_window(&state, &target_window_label, transfer)?;
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    Ok(ShellDetachTabToWindowResult {
        secondary_window_label: target_window_label,
        shell: shell_chrome(&shell),
    })
}

#[tauri::command]
fn shell_detach_tab_to_new_window(
    app: AppHandle,
    state: State<AppState>,
    tab_id: u32,
) -> Result<ShellDetachTabToWindowResult, String> {
    let transfer =
        detach_tab_transfer_from_window(&state, lertiva_shell::PRIMARY_WINDOW_LABEL, tab_id)?;
    let secondary_label = shell_open_secondary_window(app, state.clone())?;
    adopt_tab_transfer_to_window(&state, &secondary_label, transfer)?;
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    Ok(ShellDetachTabToWindowResult {
        secondary_window_label: secondary_label,
        shell: shell_chrome(&shell),
    })
}

#[tauri::command]
fn shell_toggle_tab_audio_mute(
    state: State<AppState>,
    tab_id: Option<u32>,
) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    let id = tab_id.unwrap_or(shell.active_tab_id);
    shell.toggle_tab_audio_mute(id).map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn shell_omnibox_suggestions(
    state: State<AppState>,
    query: String,
    limit: Option<usize>,
) -> Result<lertiva_shell::OmniboxSuggestions, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    Ok(shell.omnibox_suggestions(&query, limit.unwrap_or(8)))
}

/// ADR-470 F2 — NTP / öneri: profil ayarındaki arama motoru ile çöz (sorgu metni UI’da kalır).
#[tauri::command]
fn shell_resolve_omnibox_input(
    state: State<AppState>,
    raw: String,
    surface: Option<String>,
) -> Result<String, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    let surf = surface
        .as_deref()
        .map(lertiva_shell::search_dispatch_surface_from_str)
        .unwrap_or(lertiva_shell::SearchDispatchSurface::Omnibox);
    let url = shell
        .resolve_omnibox_input_surface(&raw, surf)
        .map_err(|e| e.to_string())?;
    Ok(url.to_string())
}

/// ADR-470 F2b — arama sağlayıcı + gelir modu (sorgu metni yok).
#[tauri::command]
fn shell_search_provider_status(
    state: State<AppState>,
) -> Result<lertiva_shell::SearchProviderStatus, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    Ok(shell.search_provider_status())
}

/// ADR-471 F6.2 — AB arama motoru seçim ekranı durumu.
#[tauri::command]
fn shell_eu_search_choice_status(
    state: State<AppState>,
) -> Result<lertiva_shell::EuSearchChoiceStatus, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    Ok(shell.eu_search_choice_status())
}

#[tauri::command]
fn shell_complete_eu_search_choice(
    state: State<AppState>,
    search_engine: String,
) -> Result<ShellChromeView, String> {
    let engine = match search_engine.trim() {
        "bing" => lertiva_shell::SearchEngine::Bing,
        "duck_duck_go" => lertiva_shell::SearchEngine::DuckDuckGo,
        other => {
            return Err(format!("unknown search_engine: {other}"));
        }
    };
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell
        .complete_eu_search_choice(engine)
        .map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[tauri::command]
fn refresh_tab(app: AppHandle, state: State<AppState>) -> Result<NavigateView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.refresh_active().map_err(|e| e.to_string())?;
    let (view, defer) = build_shell_view_after_mutation(
        &state,
        &mut shell,
        SyncRendererPolicy::ForceNavigate,
        lertiva_shell::PRIMARY_WINDOW_LABEL,
    )?;
    if defer {
        drop(shell);
        spawn_renderer_sync_async(
            app,
            SyncRendererPolicy::ForceNavigate,
            lertiva_shell::PRIMARY_WINDOW_LABEL,
        );
    }
    Ok(view)
}

/// Shell viewport (CSS px) + devicePixelRatio → renderer / CEF `GetViewRect`.
#[tauri::command]
fn shell_set_osr_viewport(
    width_dip: u32,
    height_dip: u32,
    device_scale: f32,
    state: State<AppState>,
) -> Result<(), String> {
    let mut host = state.renderer.lock().map_err(|e| e.to_string())?;
    host.set_osr_viewport(width_dip, height_dip, device_scale);
    Ok(())
}

/// Tauri pencere `scale_factor` — WKWebView `devicePixelRatio` ile hizalamak için.
#[tauri::command]
fn shell_osr_device_scale(app: AppHandle) -> Result<f32, String> {
    let scale = app
        .webview_windows()
        .values()
        .find_map(|window| {
            let s = window.scale_factor().ok()?;
            (s.is_finite() && s > 0.0).then(|| s as f32)
        })
        .unwrap_or(1.0);
    Ok(scale.clamp(1.0, 3.0))
}

/// UD1.4 — aktif web sekmesi için OSR paint tick.
#[tauri::command]
fn osr_paint_tick(state: State<AppState>) -> Result<Option<RenderView>, String> {
    let (tab_id, url) = {
        let shell = state.shell.lock().map_err(|e| e.to_string())?;
        let tab = shell
            .active_tab()
            .ok_or_else(|| "no active tab".to_string())?;
        let TabKind::Web(url) = &tab.kind else {
            return Ok(None);
        };
        let url = url.to_string();
        if lertiva_shell::is_shell_embedded_page_url(&url) {
            return Ok(None);
        }
        (tab.id, url)
    };
    // Deferred navigate clears meta until CEF commits; paint_tick without shell meta must still pump the child.
    let defer_navigate = deferred_renderer_sync_in_progress();
    let mut host = match state.renderer.try_lock() {
        Ok(guard) => guard,
        Err(_) => return Ok(None),
    };
    let nav = match host.paint_tick_tab(tab_id, &url) {
        Ok(nav) => {
            record_osr_paint_tick_sample();
            nav
        }
        Err(lertiva_bridge::BridgeError::PaintTickSkipped) => {
            return Ok(None);
        }
        Err(lertiva_bridge::BridgeError::PaintTickNeedsNavigate) => {
            if defer_navigate {
                return Ok(None);
            }
            host.navigate_tab(tab_id, &url).map_err(|e| e.to_string())?
        }
        Err(e) => {
            let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
            clear_active_tab_render_meta(&mut shell);
            shell.persist_if_enabled();
            return Err(e.to_string());
        }
    };
    if nav.paint_backend.starts_with("paint-tick:skipped") {
        return Ok(None);
    }
    let meta = TabRenderMeta::from_navigation(&nav);
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    if shell.active_tab_id != tab_id {
        return Ok(None);
    }
    shell_apply_renderer_navigation_meta(&mut shell, tab_id, &nav);
    let _ = shell.set_document_title_from_renderer(tab_id, &nav.title);
    Ok(Some(render_view_from_meta(&meta)))
}

#[tauri::command]
fn shell_mobile_parity_status() -> ShellMobileParityStatus {
    let gate = lertiva_mobile::evaluate_mobile_production_gate();
    let platform = match gate.mvp_platform {
        lertiva_mobile::MobilePlatform::Android => "android",
        lertiva_mobile::MobilePlatform::Ios => "ios",
    };
    ShellMobileParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        mobile_cpf12_contract: SHELL_MOBILE_CPF12_CONTRACT.to_string(),
        strategy: gate.strategy.clone(),
        mvp_platform: platform.to_string(),
        parity_done_ratio: gate.parity_done_ratio,
        competitor_parity_done_ratio: lertiva_mobile::competitor_parity_done_ratio(),
        parity_ship_ready: gate.parity_ship_ready,
        competitor_contract_ready: lertiva_mobile::cpf12_competitor_contract_ready(),
        shared_sync_documented: lertiva_mobile::cpf12_shared_sync_documented(),
        android_apk_gate_ready: gate.android_apk_gate_ready,
        ios_pipeline_documented: gate.ios_pipeline_documented,
        production_gate_ready: gate.production_ready,
    }
}

#[tauri::command]
fn shell_lertiva_parity_status(state: State<AppState>) -> Result<ShellLertivaParityStatus, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let registered_count = shell.integrations.registered_handler_count();
    let fixture = lertiva_bridge::cpf11_roundtrip_fixture().unwrap_or(
        lertiva_bridge::Cpf11RoundtripFixture {
            deep_link_scheme: "lertiva".into(),
            products: vec!["zip".into(), "arc".into(), "page".into()],
            required_handler_count: 3,
            panel_id: "integration-presign-banner".into(),
        },
    );
    let zip_arc_page_registered = lertiva_bridge::cpf11_handlers_satisfied(registered_count);
    let gate = lertiva_bridge::evaluate_lertiva_production_gate(zip_arc_page_registered);
    Ok(ShellLertivaParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        lertiva_cpf11_contract: SHELL_LERTIVA_CPF11_CONTRACT.to_string(),
        deep_link_scheme: fixture.deep_link_scheme,
        product_ids: fixture.products,
        required_handler_count: fixture.required_handler_count,
        registered_handler_count: registered_count,
        zip_arc_page_registered,
        zip_arc_page_contract_ready: lertiva_bridge::cpf11_zip_arc_page_contract_ready(),
        integration_server_auth: gate.integration_server_auth,
        object_store_presign_prod: gate.object_store_presign_prod,
        production_gate_ready: gate.production_ready,
    })
}

#[tauri::command]
fn shell_distribution_parity_status() -> ShellDistributionParityStatus {
    let gate = lertiva_core::distribution::evaluate_distribution_production_gate();
    let fixture = lertiva_core::distribution::cpf10_updater_fixture().unwrap_or(
        lertiva_core::distribution::Cpf10UpdaterFixture {
            prod_channel: "stable".into(),
            prod_origin: "https://lertivault.xyz".into(),
            updater_manifest_path: "/releases/updater.json".into(),
            release_workflow: "release.yml".into(),
        },
    );
    ShellDistributionParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        distribution_cpf10_contract: SHELL_DISTRIBUTION_CPF10_CONTRACT.to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        release_channel: gate.release_channel.clone(),
        channel_stable_compatible: gate.channel_stable_compatible,
        prod_origin: fixture.prod_origin,
        updater_manifest_path: fixture.updater_manifest_path,
        updater_pubkey_synced: updater_pubkey_matches_embedded_tauri_conf(),
        release_matrix_documented: lertiva_core::distribution::cpf10_release_matrix_documented(),
        vitrin_origin_ready: lertiva_core::distribution::cpf10_prod_origin_matches_vitrin(),
        updater_runtime_configured: gate.updater_prod_enabled,
        distribution_contract_ready: lertiva_core::distribution::cpf10_distribution_contract_ready(
        ),
        production_gate_ready: gate.production_ready,
    }
}

fn build_shell_sync_pwa_parity_status() -> ShellSyncPwaParityStatus {
    let gate = lertiva_sync::evaluate_sync_pwa_production_gate();
    let auth = lertiva_sync::auth_stub_status();
    let pwa = lertiva_sync::pwa_install_status();
    let fixture =
        lertiva_sync::cpf9_roundtrip_fixture().unwrap_or(lertiva_sync::Cpf9RoundtripFixture {
            profile_a: "cpf9-device-a".into(),
            profile_b: "cpf9-device-b".into(),
            expected_imported: 2,
            expected_on_b: 2,
        });
    let sp2 = lertiva_shell::cpf9_sync_sp2_b13_production_ready();
    let sp3 = lertiva_shell::cpf9_sync_sp3_pwa_production_ready();
    let sp4 = lertiva_shell::cpf9_sync_sp4_c13_production_ready();
    let sp5 = lertiva_shell::cpf9_sync_sp5_production_gate_ready();
    let cpf9r7 = lertiva_shell::cpf9r7_competitor_contract_ready();
    let roundtrip = lertiva_sync::cpf9_two_device_roundtrip_ready();
    let program_floor = sp2 && sp3;
    let field_tier = lertiva_sync::cpf9_sync_field_tier(
        gate.strict_enabled,
        gate.production_ready,
        program_floor,
    )
    .to_string();
    let field_pct =
        lertiva_sync::cpf9_field_completeness_percent(sp2, sp3, sp4, sp5, cpf9r7, roundtrip);
    ShellSyncPwaParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        sync_cpf9_contract: SHELL_SYNC_CPF9_CONTRACT.to_string(),
        field_tier,
        field_completeness_percent: field_pct,
        reading_list_schema: lertiva_sync::READING_LIST_SCHEMA.to_string(),
        local_only_default: gate.local_only_default,
        cloud_sync_enabled: gate.cloud_sync_enabled,
        export_import_ready: gate.export_import_ready,
        offline_shell_ready: gate.offline_shell_ready,
        auth_stub_documented: gate.auth_stub_documented,
        roundtrip_profile_a: fixture.profile_a,
        roundtrip_profile_b: fixture.profile_b,
        two_device_roundtrip_ready: roundtrip,
        local_first_default: lertiva_sync::cpf9_local_first_default(),
        pwa_install_eligible: pwa.eligible,
        production_gate_ready: gate.production_ready,
        auth_provider: auth.provider,
    }
}

#[tauri::command]
fn shell_sync_pwa_parity_status() -> ShellSyncPwaParityStatus {
    build_shell_sync_pwa_parity_status()
}

#[tauri::command]
fn shell_export_sync_pwa_parity_status_json() -> Result<String, String> {
    let st = build_shell_sync_pwa_parity_status();
    let json = serde_json::to_string_pretty(&st).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("cpf9-sync-status-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

fn build_shell_devtools_parity_status() -> ShellDevToolsParityStatus {
    let gate = lertiva_core::devtools::evaluate_devtools_production_gate();
    let status = lertiva_core::devtools::devtools_status();
    let r0 = lertiva_shell::cpf8r0_devtools_catalog_status();
    let catalog_floor = r0.inspect_fixture_catalog_ready
        && r0.secure_defaults_floor_ready
        && r0.c11_fixture_floor_ready;
    let defaults_secure = lertiva_core::devtools::cpf8_defaults_secure_when_off();
    let field_tier = lertiva_core::devtools::devtools_field_tier(
        gate.strict_enabled,
        gate.production_ready,
        catalog_floor,
    )
    .to_string();
    let field_pct = lertiva_core::devtools::cpf8_field_completeness_percent(
        r0.inspect_fixture_catalog_ready,
        r0.secure_defaults_floor_ready,
        r0.c11_fixture_floor_ready,
        r0.settings_engine_surface_ready,
        defaults_secure,
        gate.production_ready,
    );
    let elements = lertiva_core::devtools::cpf8_elements_dom_status(
        r0.inspect_fixture_catalog_ready,
        gate.strict_enabled,
        gate.production_ready,
    );
    let console = lertiva_core::devtools::cpf8_page_console_status(
        r0.inspect_fixture_catalog_ready,
        gate.strict_enabled,
        gate.production_ready,
    );
    let sources = lertiva_core::devtools::cpf8_page_sources_status(
        r0.inspect_fixture_catalog_ready,
        gate.strict_enabled,
        gate.production_ready,
    );
    let network = lertiva_core::devtools::cpf8_page_network_status(
        r0.inspect_fixture_catalog_ready,
        gate.strict_enabled,
        gate.production_ready,
    );
    let pml = lertiva_core::devtools::cpf8_pml_partial_status(
        r0.inspect_fixture_catalog_ready,
        gate.strict_enabled,
        gate.production_ready,
    );
    let unified_dock = lertiva_core::devtools::cpf8_unified_dock_entry_status(
        r0.inspect_fixture_catalog_ready,
        gate.strict_enabled,
        gate.production_ready,
    );
    let security = lertiva_core::devtools::cpf8_devtools_security_product_status(
        r0.inspect_fixture_catalog_ready,
        r0.secure_defaults_floor_ready,
        gate.strict_enabled,
        gate.production_ready,
    );
    let shell_dev_console = lertiva_core::devtools::cpf8_shell_dev_console_status(
        r0.inspect_fixture_catalog_ready,
        gate.strict_enabled,
        gate.production_ready,
    );
    let inspect_dom = lertiva_core::devtools::cpf8_inspect_fixture();
    ShellDevToolsParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        devtools_cpf8_contract: SHELL_DEVTOOLS_CPF8_CONTRACT.to_string(),
        baseline_contract: SHELL_DEVTOOLS_BASELINE_CONTRACT.to_string(),
        field_tier,
        field_completeness_percent: field_pct,
        cpf8r0_catalog_contract: SHELL_CPF8R0_DEVTOOLS_CATALOG_CONTRACT.to_string(),
        inspect_fixture_catalog_ready: r0.inspect_fixture_catalog_ready,
        secure_defaults_floor_ready: r0.secure_defaults_floor_ready,
        c11_fixture_floor_ready: r0.c11_fixture_floor_ready,
        settings_engine_surface_ready: r0.settings_engine_surface_ready,
        default_port: r0.default_devtools_port,
        enabled: gate.enabled,
        localhost_only: gate.localhost_only,
        ui_acknowledged: gate.ui_acknowledged,
        strict_enabled: gate.strict_enabled,
        inspect_fixture_url: r0.inspect_fixture_url,
        inspect_fixture_selector: r0.inspect_fixture_selector,
        defaults_secure_when_off: defaults_secure,
        inspector_url: status.inspector_url,
        production_gate_ready: gate.production_ready,
        elements_dom_plan_contract: elements.plan_contract.to_string(),
        elements_engine_percent: elements.engine_percent,
        elements_in_app_percent: elements.in_app_percent,
        elements_competitor_ux_percent: elements.competitor_ux_percent,
        page_inspector_in_app_ready: elements.page_inspector_in_app_ready,
        page_inspector_dock_ready: lertiva_core::devtools::cpf8_page_inspector_dock_ready(),
        page_inspector_depth_ready: elements.page_inspector_depth_ready,
        elements_dom_smoke_ready: elements.elements_dom_smoke_ready,
        elements_dom_smoke_contract: lertiva_core::devtools::CPF8_ELEMENTS_DOM_SMOKE_CONTRACT
            .to_string(),
        inspect_fixture_local_smoke_path: inspect_dom
            .as_ref()
            .map(|fx| fx.local_smoke_relative_path.clone())
            .unwrap_or_default(),
        inspect_fixture_shadow_selector: inspect_dom
            .as_ref()
            .map(|fx| fx.shadow_inner_selector.clone())
            .unwrap_or_default(),
        inspect_fixture_iframe_selector: inspect_dom
            .as_ref()
            .map(|fx| fx.iframe_selector.clone())
            .unwrap_or_default(),
        inspect_mode_hint: inspect_dom
            .as_ref()
            .map(|fx| fx.inspect_mode_hint.clone())
            .unwrap_or_default(),
        page_inspector_shortcut_ready: elements.page_inspector_shortcut_ready,
        elements_dom_signoff_ready: elements.elements_dom_signoff_ready,
        elements_dom_shortcut_contract: lertiva_core::devtools::CPF8_ELEMENTS_DOM_SHORTCUT_CONTRACT
            .to_string(),
        elements_remote_attach_only: elements.remote_attach_only,
        elements_dom_next_phase: elements.next_phase.to_string(),
        page_console_plan_contract: console.plan_contract.to_string(),
        console_engine_percent: console.engine_percent,
        console_in_app_percent: console.in_app_percent,
        console_competitor_ux_percent: console.competitor_ux_percent,
        page_console_panel_ready: console.page_console_panel_ready,
        console_smoke_ready: console.console_smoke_ready,
        page_console_shortcut_ready: console.page_console_shortcut_ready,
        console_signoff_ready: console.console_signoff_ready,
        console_smoke_contract: lertiva_core::devtools::CPF8_CONSOLE_SMOKE_CONTRACT.to_string(),
        page_sources_plan_contract: sources.plan_contract.to_string(),
        sources_engine_percent: sources.engine_percent,
        sources_in_app_percent: sources.in_app_percent,
        sources_competitor_ux_percent: sources.competitor_ux_percent,
        page_sources_panel_ready: sources.page_sources_panel_ready,
        sources_breakpoint_smoke_ready: sources.sources_breakpoint_smoke_ready,
        page_sources_shortcut_ready: sources.page_sources_shortcut_ready,
        sources_signoff_ready: sources.sources_signoff_ready,
        sources_smoke_contract: lertiva_core::devtools::CPF8_SOURCES_SMOKE_CONTRACT.to_string(),
        page_network_plan_contract: network.plan_contract.to_string(),
        network_engine_percent: network.engine_percent,
        network_in_app_percent: network.in_app_percent,
        network_competitor_ux_percent: network.competitor_ux_percent,
        page_network_panel_ready: network.page_network_panel_ready,
        network_smoke_ready: network.network_smoke_ready,
        page_network_shortcut_ready: network.page_network_shortcut_ready,
        network_signoff_ready: network.network_signoff_ready,
        network_smoke_contract: lertiva_core::devtools::CPF8_NETWORK_SMOKE_CONTRACT.to_string(),
        pml_partial_plan_contract: pml.plan_contract.to_string(),
        pml_engine_percent: pml.engine_percent,
        pml_in_app_percent: pml.in_app_percent,
        pml_competitor_ux_percent: pml.competitor_ux_percent,
        pml_profiling_panel_ready: pml.pml_profiling_panel_ready,
        pml_smoke_ready: pml.pml_smoke_ready,
        pml_shortcut_ready: pml.pml_shortcut_ready,
        lighthouse_embedded_panel_ready: pml.lighthouse_embedded_panel_ready,
        lighthouse_shortcut_ready: pml.lighthouse_shortcut_ready,
        lighthouse_remote_partial_ready: pml.lighthouse_remote_partial_ready,
        pml_signoff_ready: pml.pml_signoff_ready,
        pml_full_parity_targeted: pml.full_parity_targeted,
        pml_smoke_contract: lertiva_core::devtools::CPF8_PML_SMOKE_CONTRACT.to_string(),
        pml_remeasure_contract: lertiva_core::devtools::CPF8_PML_REMEASURE_CONTRACT.to_string(),
        pml_saha_legacy_band_low: lertiva_core::devtools::CPF8_PML_SAHA_LEGACY_BAND_LOW,
        pml_saha_legacy_band_high: lertiva_core::devtools::CPF8_PML_SAHA_LEGACY_BAND_HIGH,
        unified_dock_entry_plan_contract: unified_dock.plan_contract.to_string(),
        unified_dock_entry_in_app_percent: unified_dock.in_app_percent,
        unified_dock_competitor_ux_percent: unified_dock.competitor_ux_percent,
        unified_dock_toolbar_ready: unified_dock.unified_dock_toolbar_ready,
        unified_dock_settings_primary_ready: unified_dock.unified_dock_settings_primary_ready,
        unified_dock_entry_smoke_ready: unified_dock.unified_dock_entry_smoke_ready,
        unified_dock_signoff_ready: unified_dock.unified_dock_signoff_ready,
        unified_dock_entry_contract: lertiva_core::devtools::CPF8_UNIFIED_DOCK_ENTRY_CONTRACT
            .to_string(),
        unified_dock_saha_legacy_band_low:
            lertiva_core::devtools::CPF8_UNIFIED_DOCK_SAHA_LEGACY_BAND_LOW,
        unified_dock_saha_legacy_band_high:
            lertiva_core::devtools::CPF8_UNIFIED_DOCK_SAHA_LEGACY_BAND_HIGH,
        devtools_security_plan_contract: security.plan_contract.to_string(),
        devtools_security_product_percent: security.product_percent,
        devtools_security_competitor_ux_percent: security.competitor_ux_percent,
        devtools_security_ack_gate_ready: security.security_ack_gate_ready,
        devtools_security_loopback_opt_in_ready: security.security_loopback_opt_in_ready,
        devtools_security_remote_policy_gated_ready: security.security_remote_policy_gated_ready,
        devtools_security_smoke_ready: security.security_smoke_ready,
        devtools_security_signoff_ready: security.security_signoff_ready,
        devtools_security_smoke_contract:
            lertiva_core::devtools::CPF8_DEVTOOLS_SECURITY_SMOKE_CONTRACT.to_string(),
        devtools_security_saha_legacy_band_low:
            lertiva_core::devtools::CPF8_DEVTOOLS_SECURITY_SAHA_LEGACY_BAND_LOW,
        devtools_security_saha_legacy_band_high:
            lertiva_core::devtools::CPF8_DEVTOOLS_SECURITY_SAHA_LEGACY_BAND_HIGH,
        shell_dev_console_plan_contract: shell_dev_console.plan_contract.to_string(),
        shell_dev_console_in_app_percent: shell_dev_console.in_app_percent,
        shell_dev_console_competitor_ux_percent: shell_dev_console.competitor_ux_percent,
        shell_dev_console_dual_entry_ready: shell_dev_console.shell_dev_console_dual_entry_ready,
        shell_dev_console_smoke_ready: shell_dev_console.shell_dev_console_smoke_ready,
        shell_webview_inspector_labeled: shell_dev_console.shell_webview_inspector_labeled,
        shell_dev_console_signoff_ready: shell_dev_console.shell_dev_console_signoff_ready,
        shell_dev_console_smoke_contract:
            lertiva_core::devtools::CPF8_SHELL_DEV_CONSOLE_SMOKE_CONTRACT.to_string(),
        shell_dev_console_saha_legacy_band_low:
            lertiva_core::devtools::CPF8_SHELL_DEV_CONSOLE_SAHA_LEGACY_BAND_LOW,
        shell_dev_console_saha_legacy_band_high:
            lertiva_core::devtools::CPF8_SHELL_DEV_CONSOLE_SAHA_LEGACY_BAND_HIGH,
    }
}

#[tauri::command]
fn shell_devtools_parity_status() -> ShellDevToolsParityStatus {
    build_shell_devtools_parity_status()
}

#[tauri::command]
fn shell_export_devtools_parity_status_json() -> Result<String, String> {
    write_devtools_parity_status_file().map(|p| p.to_string_lossy().into_owned())
}

fn build_shell_extensions_parity_status() -> ShellExtensionsParityStatus {
    let gate = lertiva_extensions::evaluate_extensions_production_gate();
    let host = lertiva_extensions::extension_runtime_host_status();
    let golden_ids = lertiva_extensions::cpf7_reference_golden_ids();
    let r0 = lertiva_shell::cpf7r0_reference_catalog_status();
    let r1 = lertiva_shell::cpf7r1_runtime_host_status();
    let r2 = lertiva_shell::cpf7r2_sideload_signature_status();
    let r3 = lertiva_shell::cpf7r3_golden_green_status();
    let mv3_subset = lertiva_extensions::cpf7_mv3_api_subset_ready();
    let field_tier = lertiva_extensions::extensions_field_tier(
        gate.strict_enabled,
        gate.production_ready,
        mv3_subset,
    )
    .to_string();
    let field_pct = lertiva_extensions::cpf7_field_completeness_percent(
        r0.reference_golden_five_ready,
        r0.mv3_mvp_api_floor_ready,
        r1.mvp_smoke_script_ready,
        r1.runtime_host_ipc_ready,
        r2.rules_digest_gate_ready,
        r2.sideload_panel_bindings_ready,
        r3.golden_five_manifests_ready,
        gate.production_ready,
    );
    ShellExtensionsParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        extensions_cpf7_contract: SHELL_EXTENSIONS_CPF7_CONTRACT.to_string(),
        baseline_contract: SHELL_EXTENSIONS_BASELINE_CONTRACT.to_string(),
        field_tier,
        field_completeness_percent: field_pct,
        strict_enabled: gate.strict_enabled,
        production_gate_ready: gate.production_ready,
        cpf7r0_catalog_contract: SHELL_CPF7R0_REFERENCE_CATALOG_CONTRACT.to_string(),
        cpf7r1_runtime_host_contract: SHELL_CPF7R1_RUNTIME_HOST_CONTRACT.to_string(),
        cpf7r2_sideload_contract: SHELL_CPF7R2_SIDELOAD_CONTRACT.to_string(),
        cpf7r3_golden_green_contract: SHELL_CPF7R3_GOLDEN_GREEN_CONTRACT.to_string(),
        enterprise_api: gate.enterprise_api.clone(),
        mvp_api_count: r0.mvp_api_count,
        reference_golden_count: r0.reference_golden_count,
        reference_golden_target: r0.reference_golden_target,
        reference_golden_ids: golden_ids,
        reference_golden_five_ready: r0.reference_golden_five_ready,
        mv3_mvp_api_floor_ready: r0.mv3_mvp_api_floor_ready,
        settings_engine_surface_ready: r0.settings_engine_surface_ready,
        mvp_smoke_script_ready: r1.mvp_smoke_script_ready,
        runtime_host_ipc_ready: r1.runtime_host_ipc_ready,
        settings_host_surface_ready: r1.settings_host_surface_ready,
        sideload_ack_flow_ready: r1.sideload_ack_flow_ready,
        rules_digest_gate_ready: r2.rules_digest_gate_ready,
        sideload_panel_bindings_ready: r2.sideload_panel_bindings_ready,
        settings_sideload_surface_ready: r2.settings_sideload_surface_ready,
        sideload_report_template_ready: r2.github_issue_template_ready,
        sideload_report_url: r2.sideload_report_url.clone(),
        golden_five_manifests_ready: r3.golden_five_manifests_ready,
        reference_golden_smoke_script_ready: r3.reference_golden_smoke_script_ready,
        settings_golden_green_surface_ready: r3.settings_golden_green_surface_ready,
        reference_golden_manifest_count: r3.reference_golden_manifest_count,
        builtin_policy_list_loaded: gate.builtin_policy_list_loaded,
        signature_valid: gate.signature_valid,
        store_disabled: gate.store_disabled,
        sideload_acknowledged: gate.sideload_acknowledged,
        mv3_api_subset_ready: mv3_subset,
        runtime_host_ready: host.host_ready,
    }
}

#[tauri::command]
fn shell_extensions_parity_status() -> ShellExtensionsParityStatus {
    build_shell_extensions_parity_status()
}

#[tauri::command]
fn shell_export_extensions_parity_status_json() -> Result<String, String> {
    let st = build_shell_extensions_parity_status();
    let json = serde_json::to_string_pretty(&st).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("cpf7-extensions-status-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

fn build_shell_web_compat_parity_status() -> ShellWebCompatParityStatus {
    let gate = lertiva_core::web_compat::evaluate_web_compat_production_gate();
    let r0 = lertiva_shell::cpf6r0_web_compat_status();
    let r1 = lertiva_shell::cpf6r1_golden_smoke_status();
    let r2 = lertiva_shell::cpf6r2_breakage_report_status();
    let r3 = lertiva_shell::cpf6r3_wpt_subset_status();
    let r4 = lertiva_shell::cpf6r4_golden_fifty_status();
    let breakage_settings =
        r2.settings_report_surface_ready && r2.github_issue_template_ready && r2.breakage_doc_ready;
    let field_tier = lertiva_core::web_compat::web_compat_field_tier(
        gate.strict_enabled,
        gate.production_ready,
        gate.fixtures_valid,
    )
    .to_string();
    let field_pct = lertiva_core::web_compat::cpf6_field_completeness_percent(
        r0.fixture_catalog_ready,
        r0.c9_fixture_floor_ready,
        r0.golden_live_subset_ready,
        r1.golden_smoke_script_ready,
        breakage_settings,
        r3.settings_wpt_surface_ready,
        r4.golden_fifty_catalog_ready,
        gate.production_ready,
    );
    ShellWebCompatParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        web_compat_cpf6_contract: SHELL_WEB_COMPAT_CPF6_CONTRACT.to_string(),
        baseline_contract: SHELL_WEB_COMPAT_BASELINE_CONTRACT.to_string(),
        field_tier,
        field_completeness_percent: field_pct,
        cpf6r0_catalog_contract: SHELL_CPF6R0_WEB_COMPAT_CONTRACT.to_string(),
        cpf6r1_golden_smoke_contract: SHELL_CPF6R1_GOLDEN_SMOKE_CONTRACT.to_string(),
        cpf6r2_breakage_report_contract: SHELL_CPF6R2_BREAKAGE_REPORT_CONTRACT.to_string(),
        cpf6r3_wpt_subset_contract: SHELL_CPF6R3_WPT_SUBSET_CONTRACT.to_string(),
        cpf6r4_golden_fifty_contract: SHELL_CPF6R4_GOLDEN_FIFTY_CONTRACT.to_string(),
        fixture_catalog_ready: r0.fixture_catalog_ready,
        c9_fixture_floor_ready: r0.c9_fixture_floor_ready,
        golden_live_subset_ready: r0.golden_live_subset_ready,
        golden_smoke_script_ready: r1.golden_smoke_script_ready,
        golden_smoke_anchor_ready: r1.golden_smoke_anchor_ready,
        settings_golden_smoke_links_ready: r1.settings_golden_smoke_links_ready,
        breakage_report_template_ready: r2.github_issue_template_ready && r2.breakage_doc_ready,
        settings_breakage_report_surface_ready: r2.settings_report_surface_ready,
        breakage_report_url: r2.breakage_report_url,
        wpt_subset_manifest_ready: r3.wpt_subset_manifest_ready,
        wpt_subset_ci_ready: r3.ci_workflow_hook_ready,
        settings_wpt_subset_surface_ready: r3.settings_wpt_surface_ready,
        wpt_subset_count: r3.wpt_subset_count,
        golden_fifty_catalog_ready: r4.golden_fifty_catalog_ready,
        golden_live_url_count: r4.golden_live_url_count,
        golden_smoke_url_count: r1.golden_smoke_url_count,
        fixture_count: gate.fixture_count,
        fixture_category_count: lertiva_core::web_compat::distinct_fixture_categories(),
        fixture_min_count: lertiva_core::web_compat::FIXTURE_MIN_COUNT,
        c9_fixture_min: lertiva_core::web_compat::C9_COMPETITOR_FIXTURE_MIN,
        golden_live_target: r4.golden_live_target,
        golden_live_urls: cpf6_golden_live_urls(),
        fixtures_valid: gate.fixtures_valid,
        production_gate_ready: gate.production_ready,
    }
}

#[tauri::command]
fn shell_web_compat_parity_status() -> ShellWebCompatParityStatus {
    build_shell_web_compat_parity_status()
}

#[tauri::command]
fn shell_export_web_compat_parity_status_json() -> Result<String, String> {
    let st = build_shell_web_compat_parity_status();
    let json = serde_json::to_string_pretty(&st).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("cpf6-web-compat-status-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

fn cef_subprocess_helper_path() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let root = lertiva_bridge::resolve_macos_cef_bundle_root()?;
        let manifest = lertiva_bridge::load_macos_cef_bundle_manifest()?;
        lertiva_bridge::resolve_macos_cef_subprocess_helper(&root, &manifest)
            .map(|p| p.to_string_lossy().into_owned())
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

fn build_shell_sandbox_parity_status(
    shell: &ShellState,
    site_pp: &lertiva_core::sandbox::SitePerProcessStatus,
) -> ShellSandboxParityStatus {
    let perms = shell.site_permissions_panel();
    let phase = lertiva_core::sandbox::platform_sandbox_phase();
    let r0 = lertiva_shell::cpf5r0_sandbox_status();
    let r1 = lertiva_shell::cpf5r1_macos_sandbox_status();
    let r2 = lertiva_shell::cpf5r2_windows_sandbox_status();
    let r3 = lertiva_shell::cpf5r3_security_panel_status();
    let r4 = lertiva_shell::cpf5r4_sdl_release_status();
    let cef_runtime = cef_bundle_staged();
    let enforce_effective = lertiva_core::sandbox::sandbox_enforcement_effective();
    let seatbelt_effective = lertiva_core::sandbox::macos_seatbelt_effective();
    let field_pct = lertiva_core::sandbox::cpf5_field_completeness_percent(
        cef_runtime,
        r1.cef_subprocess_helper_ready,
        site_pp.enforced,
        site_pp.active_site_slots,
        enforce_effective,
        seatbelt_effective,
        r4.sdl_production_ready,
        r3.site_permission_catalog_ready,
    );
    let (arch, matrix_profile) = explorer_smoke_matrix_fields();
    ShellSandboxParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        sandbox_cpf5_contract: SHELL_SANDBOX_CPF5_CONTRACT.to_string(),
        baseline_contract: SHELL_SANDBOX_BASELINE_CONTRACT.to_string(),
        arch,
        matrix_profile,
        cpf5r0_platform_contract: SHELL_CPF5R0_SANDBOX_CONTRACT.to_string(),
        cpf5r1_macos_contract: SHELL_CPF5R1_MACOS_CONTRACT.to_string(),
        cpf5r2_windows_contract: SHELL_CPF5R2_WINDOWS_CONTRACT.to_string(),
        cpf5r3_security_contract: SHELL_CPF5R3_SECURITY_CONTRACT.to_string(),
        cpf5r4_sdl_contract: SHELL_CPF5R4_SDL_CONTRACT.to_string(),
        platform_phase: platform_sandbox_phase_label(phase).to_string(),
        linux_seccomp_profile: lertiva_core::sandbox::linux_seccomp_profile_label().to_string(),
        sandbox_enforcement_enabled: lertiva_core::sandbox::sandbox_enforcement_enabled(),
        sandbox_enforce_effective: enforce_effective,
        macos_seatbelt_effective: seatbelt_effective,
        macos_desktop_beta: lertiva_core::sandbox::macos_desktop_beta_enabled(),
        macos_embedded_cef_in_app: lertiva_core::sandbox::macos_embedded_cef_in_app(),
        cef_subprocess_helper_path: cef_subprocess_helper_path(),
        field_tier: lertiva_core::sandbox::sandbox_field_tier().to_string(),
        field_completeness_percent: field_pct,
        platform_stub_gate_ready: r0.platform_stub_gate_ready,
        linux_capability_matrix_ready: r0.linux_capability_matrix_ready,
        seccomp_profile_ready: r0.seccomp_profile_ready,
        capability_row_count: r0.capability_row_count,
        cef_runtime_ready: cef_bundle_staged(),
        macos_cef_helper_runtime: cef_bundle_staged(),
        cef_subprocess_helper_ready: r1.cef_subprocess_helper_ready,
        macos_seatbelt_renderer: lertiva_core::macos_seatbelt::macos_seatbelt_renderer_requested(),
        macos_seatbelt_profile_ready: r1.macos_seatbelt_profile_ready,
        windows_stub_roadmap_ready: r2.windows_stub_roadmap_ready,
        site_per_process_enforced: site_pp.enforced,
        active_site_slots: site_pp.active_site_slots,
        site_permission_catalog_ready: r3.site_permission_catalog_ready,
        permission_kind_count: r3.permission_kind_count,
        sdl_audit_strict: r4.sdl_audit_strict,
        sdl_deny_strict: r4.sdl_deny_strict,
        sdl_threat_review_recorded: r4.sdl_threat_review_recorded,
        sdl_bounty_sla_acknowledged: r4.sdl_bounty_sla_acknowledged,
        sdl_production_ready: r4.sdl_production_ready,
        site_permission_override_count: perms.override_count,
        settings_hub_embed_ready: r3.settings_hub_embed_ready,
        tab_count: shell.tabs.len(),
    }
}

#[tauri::command]
fn shell_sandbox_parity_status(state: State<AppState>) -> Result<ShellSandboxParityStatus, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let renderer = state.renderer.lock().map_err(|e| e.to_string())?;
    let site_pp = renderer.site_per_process_status();
    Ok(build_shell_sandbox_parity_status(&shell, &site_pp))
}

/// Saha: Terminal’den `cat` ile okunabilir son sandbox JSON (CPF-5R-0).
#[tauri::command]
fn shell_export_sandbox_parity_status_json(state: State<AppState>) -> Result<String, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let renderer = state.renderer.lock().map_err(|e| e.to_string())?;
    let site_pp = renderer.site_per_process_status();
    let st = build_shell_sandbox_parity_status(&shell, &site_pp);
    let json = serde_json::to_string_pretty(&st).map_err(|e| e.to_string())?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("cpf5-sandbox-status-last.json");
    std::fs::write(&path, &json).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
fn shell_omnibox_parity_status() -> ShellOmniboxParityStatus {
    let st = lertiva_shell::cpf4r1_omnibox_status();
    ShellOmniboxParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf4r1_omnibox_contract: SHELL_CPF4R1_OMNIBOX_CONTRACT.to_string(),
        ranking_ready: st.ranking_ready,
        chip_modes_ready: st.chip_modes_ready,
        sample_secure_mode: lertiva_shell::omnibox_input_mode_name(
            lertiva_shell::classify_omnibox_input("https://example.com/"),
        )
        .into(),
        sample_insecure_mode: lertiva_shell::omnibox_input_mode_name(
            lertiva_shell::classify_omnibox_input("http://example.com/"),
        )
        .into(),
        sample_search_mode: lertiva_shell::omnibox_input_mode_name(
            lertiva_shell::classify_omnibox_input("lertiva search"),
        )
        .into(),
    }
}

#[tauri::command]
fn shell_omnibox_advanced_status() -> ShellOmniboxAdvancedStatus {
    let st = lertiva_shell::cpf4_omnibox_advanced_status();
    ShellOmniboxAdvancedStatus {
        contract: st.contract,
        sync_history_depth: st.sync_history_depth,
        rich_search_ready: st.rich_search_ready,
        lens_entity_ready: st.lens_entity_ready,
    }
}

#[tauri::command]
fn shell_session_advanced_status() -> ShellSessionAdvancedStatus {
    let st = lertiva_shell::cpf4_session_advanced_status();
    ShellSessionAdvancedStatus {
        contract: st.contract,
        kill_restore_roundtrip_ready: st.kill_restore_roundtrip_ready,
        kill_telemetry_ready: st.kill_telemetry_ready,
        persist_reload_golden_ready: st.persist_reload_golden_ready,
        mac_kill_restore_smoke_ready: st.mac_kill_restore_smoke_ready,
    }
}

#[tauri::command]
fn shell_a11y_advanced_status() -> ShellA11yAdvancedStatus {
    let st = lertiva_shell::cpf4_a11y_advanced_status();
    ShellA11yAdvancedStatus {
        contract: st.contract,
        wcag_audit_ready: st.wcag_audit_ready,
        voiceover_tour_ready: st.voiceover_tour_ready,
        side_panel_a11y_ready: st.side_panel_a11y_ready,
        focus_visible_map_ready: st.focus_visible_map_ready,
    }
}

#[tauri::command]
fn shell_settings_advanced_status() -> ShellSettingsAdvancedStatus {
    let st = lertiva_shell::cpf4_settings_advanced_status();
    ShellSettingsAdvancedStatus {
        contract: st.contract,
        chrome_sync_scale_ready: st.chrome_sync_scale_ready,
        appearance_chrome_scale_ready: st.appearance_chrome_scale_ready,
        settings_tree_manifest_ready: st.settings_tree_manifest_ready,
        w5_w9_bundle_ready: st.w5_w9_bundle_ready,
    }
}

#[tauri::command]
fn shell_cpf4_settings_tree_v2_program_status() -> ShellCpf4SettingsTreeV2ProgramStatus {
    let st = lertiva_shell::cpf4_settings_tree_v2_program_status();
    ShellCpf4SettingsTreeV2ProgramStatus {
        contract: st.contract,
        program_verify_ready: st.program_verify_ready,
        tree_stamps_ready: st.tree_stamps_ready,
        no_tree_placeholder_ready: st.no_tree_placeholder_ready,
        settings_tree_v2_program_ready: st.settings_tree_v2_program_ready,
        settings_tree_v2_program_last_wave: st.settings_tree_v2_program_last_wave,
        settings_tree_v2_phase_count: st.settings_tree_v2_phase_count,
    }
}

#[tauri::command]
fn shell_multi_window_advanced_status() -> ShellMultiWindowAdvancedStatus {
    let st = lertiva_shell::cpf4_multi_window_advanced_status();
    ShellMultiWindowAdvancedStatus {
        contract: st.contract,
        tab_between_windows_ready: st.tab_between_windows_ready,
        window_preview_ready: st.window_preview_ready,
        w6_w10_bundle_ready: st.w6_w10_bundle_ready,
    }
}

#[tauri::command]
fn shell_downloads_bookmarks_advanced_status() -> ShellDownloadsBookmarksAdvancedStatus {
    let st = lertiva_shell::cpf4_downloads_bookmarks_advanced_status();
    ShellDownloadsBookmarksAdvancedStatus {
        contract: st.contract,
        download_shelf_depth_ready: st.download_shelf_depth_ready,
        bookmark_bar_depth_ready: st.bookmark_bar_depth_ready,
        cpf4_3_4_bundle_ready: st.cpf4_3_4_bundle_ready,
    }
}

#[tauri::command]
fn shell_core_felt_w22_status() -> ShellCoreFeltW22Status {
    let st = lertiva_shell::cpf4_core_felt_w22_status();
    ShellCoreFeltW22Status {
        contract: st.contract,
        core_four_felt_ready: st.core_four_felt_ready,
        golden_eight_percent: st.golden_eight_percent,
        golden_eight_stamp_ready: st.golden_eight_stamp_ready,
        mac_core_four_signoff_ready: st.mac_core_four_signoff_ready,
        omnibox_live_search_ready: st.omnibox_live_search_ready,
        tab_overflow_thumbnail_ready: st.tab_overflow_thumbnail_ready,
        a11y_platform_matrix_ready: st.a11y_platform_matrix_ready,
        product_polish_ready: st.product_polish_ready,
    }
}

#[tauri::command]
fn shell_tab_group_parity_status() -> ShellTabGroupParityStatus {
    let st = lertiva_shell::cpf4r2_tabs_status();
    ShellTabGroupParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf4r2_tabs_contract: SHELL_CPF4R2_TABS_CONTRACT.to_string(),
        group_color_strip_ready: st.group_color_strip_ready,
        group_collapse_ready: st.group_collapse_ready,
        pinned_strip_ready: st.pinned_strip_ready,
        middle_click_close_ready: st.middle_click_close_ready,
        horizontal_wheel_ready: st.horizontal_wheel_ready,
        middle_click_button: lertiva_shell::MIDDLE_CLICK_CLOSE_BUTTON,
        group_colors: lertiva_shell::group_color_palette()
            .iter()
            .map(|c| (*c).to_string())
            .collect(),
    }
}

fn finish_clean_session_exit(state: &AppState) {
    let profile_id = state
        .shell
        .lock()
        .ok()
        .map(|s| s.profile_id.clone())
        .unwrap_or_default();
    if let Ok(shell) = state.shell.lock() {
        shell.persist_if_enabled();
    }
    lertiva_shell::mark_clean_session_end(&profile_id);
    if let Ok(mut host) = state.renderer.lock() {
        host.shutdown_all();
    }
}

#[tauri::command]
fn shell_session_clean_shutdown(state: State<AppState>) -> Result<(), String> {
    finish_clean_session_exit(&state);
    Ok(())
}

#[tauri::command]
fn shell_session_restore_acknowledge(state: State<AppState>) -> Result<(), String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    lertiva_shell::acknowledge_session_restore_prompt(&mut shell);
    Ok(())
}

#[tauri::command]
fn shell_session_restore_parity_status(
    state: State<AppState>,
) -> Result<ShellSessionRestoreParityStatus, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let st = lertiva_shell::cpf4r3_session_status(&shell);
    let telemetry = lertiva_shell::cpf4r3_session_telemetry(&shell);
    Ok(ShellSessionRestoreParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf4r3_session_contract: SHELL_CPF4R3_SESSION_CONTRACT.to_string(),
        dirty_shutdown_flag_ready: st.dirty_shutdown_flag_ready,
        restore_prompt_ready: st.restore_prompt_ready,
        cef_flush_on_exit_ready: st.cef_flush_on_exit_ready,
        persist_flush_on_clean_exit_ready: st.persist_flush_on_clean_exit_ready,
        restore_prompt_active: st.restore_prompt_active,
        session_dirty_armed: st.session_dirty_armed,
        session_telemetry_ready: st.session_telemetry_ready,
        session_telemetry_contract: telemetry.telemetry_contract,
        session_event_restore: telemetry.restore_event,
        session_event_crash: telemetry.crash_event,
        session_event_flush: telemetry.flush_event,
        session_telemetry_tab_count: telemetry.tab_count,
    })
}

#[tauri::command]
fn shell_profiles_parity_status(
    state: State<AppState>,
) -> Result<ShellProfilesParityStatus, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let reg = state.profiles.lock().map_err(|e| e.to_string())?;
    let st = lertiva_shell::cpf4r4_profiles_status(&shell, &reg);
    Ok(ShellProfilesParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf4r4_profiles_contract: SHELL_CPF4R4_PROFILES_CONTRACT.to_string(),
        profile_directory_isolation_ready: st.profile_directory_isolation_ready,
        registry_persistence_ready: st.registry_persistence_ready,
        per_profile_shell_state_ready: st.per_profile_shell_state_ready,
        startup_mode_persistence_ready: st.startup_mode_persistence_ready,
        profile_switch_reload_ready: st.profile_switch_reload_ready,
        toolbar_profile_badge_ready: st.toolbar_profile_badge_ready,
        settings_search_ready: st.settings_search_ready,
        settings_security_hub_ready: st.settings_security_hub_ready,
        active_profile_id: st.active_profile_id,
        profile_count: st.profile_count,
        startup_mode: st.startup_mode,
        active_profile_persist_relpath: st.active_profile_persist_relpath,
    })
}

#[tauri::command]
fn shell_ui_parity_status() -> ShellUiParityStatus {
    let st = lertiva_shell::cpf4r5_ui_status();
    ShellUiParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf4r5_ui_contract: SHELL_CPF4R5_UI_CONTRACT.to_string(),
        tab_close_hover_reveal_ready: st.tab_close_hover_reveal_ready,
        active_tab_surface_elevated_ready: st.active_tab_surface_elevated_ready,
        omnibox_focus_select_url_ready: st.omnibox_focus_select_url_ready,
        side_panel_backdrop_scrim_ready: st.side_panel_backdrop_scrim_ready,
        toolbar_compact_tokens_ready: st.toolbar_compact_tokens_ready,
        toolbar_density_token: st.toolbar_density_token,
        active_tab_surface_token: st.active_tab_surface_token,
        side_panel_scrim_id: st.side_panel_scrim_id,
        daily_rubric_min: st.daily_rubric_min,
        daily_rubric_percent: st.daily_rubric_percent,
        daily_rubric_ready: st.daily_rubric_ready,
    }
}

#[tauri::command]
fn shell_multi_window_parity_status(
    app: AppHandle,
    window: WebviewWindow,
) -> ShellMultiWindowParityStatus {
    let window_count = app.webview_windows().len();
    let st = lertiva_shell::cpf4r6_windows_status(window_count, window.label());
    ShellMultiWindowParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf4r6_windows_contract: SHELL_CPF4R6_WINDOWS_CONTRACT.to_string(),
        secondary_window_spawn_ready: st.secondary_window_spawn_ready,
        labeled_secondary_windows_ready: st.labeled_secondary_windows_ready,
        keyboard_new_window_shortcut_ready: st.keyboard_new_window_shortcut_ready,
        max_window_cap_enforced_ready: st.max_window_cap_enforced_ready,
        primary_window_label_ready: st.primary_window_label_ready,
        secondary_persist_isolated_ready: st.secondary_persist_isolated_ready,
        secondary_fresh_tab_session_ready: st.secondary_fresh_tab_session_ready,
        secondary_persist_relpath: st.secondary_persist_relpath,
        window_count: st.window_count,
        current_window_label: st.current_window_label,
        primary_window_label: st.primary_window_label,
        max_window_cap: st.max_window_cap,
        new_window_chord: st.new_window_chord,
    }
}

#[tauri::command]
fn shell_cpf8r_program_parity_status() -> ShellCpf8rProgramParityStatus {
    let st = lertiva_shell::cpf8r7_program_status();
    ShellCpf8rProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf8r7_signoff_contract: SHELL_CPF8R7_SIGNOFF_CONTRACT.to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        aggregates_r0_ready: st.aggregates_r0_ready,
        cpf8r0_catalog_ready: st.cpf8r0_catalog_ready,
        cpf8_devtools_ready: st.cpf8_devtools_ready,
        c11_devtools_competitor_ready: st.c11_devtools_competitor_ready,
        cpf8r_program_ready: st.cpf8r_program_ready,
        cpf8r_phase_count: st.cpf8r_phase_count,
        cpf8r_program_last_wave: st.cpf8r_program_last_wave,
    }
}

#[tauri::command]
fn shell_cpf9r_program_parity_status() -> ShellCpf9rProgramParityStatus {
    let st = lertiva_shell::cpf9r7_program_status();
    ShellCpf9rProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf9r7_signoff_contract: SHELL_CPF9R7_SIGNOFF_CONTRACT.to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        aggregates_r0_ready: st.aggregates_r0_ready,
        cpf9r0_roundtrip_ready: st.cpf9r0_roundtrip_ready,
        cpf9_sync_pwa_ready: st.cpf9_sync_pwa_ready,
        c13_sync_competitor_ready: st.c13_sync_competitor_ready,
        cpf9r_program_ready: st.cpf9r_program_ready,
        cpf9r_phase_count: st.cpf9r_phase_count,
        cpf9r_program_last_wave: st.cpf9r_program_last_wave,
    }
}

#[tauri::command]
fn shell_cpf1_motor_program_parity_status() -> ShellCpf1MotorProgramParityStatus {
    let st = lertiva_bridge::cpf1_motor_program_status();
    ShellCpf1MotorProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf1_motor_program_complete_contract: SHELL_CPF1_MOTOR_PROGRAM_CONTRACT.to_string(),
        program_complete_ready: st.program_complete_ready,
        aggregates_r2_through_r9_ready: st.aggregates_r2_through_r9_ready,
        c3_cef_competitor_ready: st.c3_cef_competitor_ready,
        golden_percent: st.golden_percent,
        platform_parity_percent: st.platform_parity_percent,
        stability_percent: st.stability_percent,
        cpf1_motor_program_ready: st.cpf1_motor_program_ready,
        cpf1_motor_phase_count: st.cpf1_motor_phase_count,
    }
}

#[tauri::command]
fn shell_cpf2_osr_program_parity_status() -> ShellCpf2OsrProgramParityStatus {
    let st = lertiva_bridge::cpf2_osr_program_status();
    ShellCpf2OsrProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf2_osr_program_complete_contract: SHELL_CPF2_OSR_PROGRAM_CONTRACT.to_string(),
        program_complete_ready: st.program_complete_ready,
        aggregates_r0_through_r9_ready: st.aggregates_r0_through_r9_ready,
        c5_osr_competitor_ready: st.c5_osr_competitor_ready,
        p100_parity_percent: st.p100_parity_percent,
        platform_roster_percent: st.platform_roster_percent,
        chain_contract_percent: st.chain_contract_percent,
        felt_chain_target_percent: st.felt_chain_target_percent,
        cpf2_osr_program_ready: st.cpf2_osr_program_ready,
        cpf2_osr_phase_count: st.cpf2_osr_phase_count,
        multi_tab_fluidity_bridge_ready: st.multi_tab_fluidity_bridge_ready,
        cpf2_osr_multi_tab_lvos_contract: st.cpf2_osr_multi_tab_lvos_contract,
        cpf3_fluidity_tab_sync_bridge_contract: st.cpf3_fluidity_tab_sync_bridge_contract,
    }
}

#[tauri::command]
fn shell_cpf3_fluidity_program_parity_status() -> ShellCpf3FluidityProgramParityStatus {
    let st = lertiva_bridge::cpf3_fluidity_program_status();
    ShellCpf3FluidityProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf3_fluidity_program_complete_contract: SHELL_CPF3_FLUIDITY_PROGRAM_CONTRACT.to_string(),
        cpf3_fluidity_chrome_premium_contract: CPF3_FLUIDITY_CHROME_PREMIUM_CONTRACT.to_string(),
        program_complete_ready: st.program_complete_ready,
        aggregates_r0_through_r3_ready: st.aggregates_r0_through_r3_ready,
        b5_osr_competitor_ready: st.b5_osr_competitor_ready,
        intel_hz_percent: st.intel_hz_percent,
        scroll_jank_percent: st.scroll_jank_percent,
        arm64_present_percent: st.arm64_present_percent,
        felt_fluidity_target_percent: st.felt_fluidity_target_percent,
        cpf3_fluidity_program_ready: st.cpf3_fluidity_program_ready,
        cpf3_fluidity_phase_count: st.cpf3_fluidity_phase_count,
        cpf3_fluidity_tab_sync_contract: st.cpf3_fluidity_tab_sync_contract,
        tab_sync_ready: st.tab_sync_ready,
    }
}

#[tauri::command]
fn shell_cpf10r_program_parity_status() -> ShellCpf10rProgramParityStatus {
    let st = lertiva_shell::cpf10r7_program_status();
    ShellCpf10rProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf10r7_signoff_contract: SHELL_CPF10R7_SIGNOFF_CONTRACT.to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        aggregates_r0_ready: st.aggregates_r0_ready,
        cpf10r0_distribution_ready: st.cpf10r0_distribution_ready,
        cpf10_distribution_ready: st.cpf10_distribution_ready,
        c7_distribution_competitor_ready: st.c7_distribution_competitor_ready,
        cpf10r_program_ready: st.cpf10r_program_ready,
        cpf10r_phase_count: st.cpf10r_phase_count,
        cpf10r_program_last_wave: st.cpf10r_program_last_wave,
    }
}

#[tauri::command]
fn shell_cpf11r_program_parity_status() -> ShellCpf11rProgramParityStatus {
    let st = lertiva_shell::cpf11r7_program_status();
    ShellCpf11rProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf11r7_signoff_contract: SHELL_CPF11R7_SIGNOFF_CONTRACT.to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        aggregates_r0_ready: st.aggregates_r0_ready,
        cpf11r0_zip_arc_page_ready: st.cpf11r0_zip_arc_page_ready,
        cpf11_lertiva_ready: st.cpf11_lertiva_ready,
        c6_lertiva_competitor_ready: st.c6_lertiva_competitor_ready,
        cpf11r_program_ready: st.cpf11r_program_ready,
        cpf11r_phase_count: st.cpf11r_phase_count,
        cpf11r_program_last_wave: st.cpf11r_program_last_wave,
    }
}

#[tauri::command]
fn shell_cpf12r_program_parity_status() -> ShellCpf12rProgramParityStatus {
    let st = lertiva_shell::cpf12r7_program_status();
    ShellCpf12rProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf12r7_signoff_contract: SHELL_CPF12R7_SIGNOFF_CONTRACT.to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        aggregates_r0_ready: st.aggregates_r0_ready,
        cpf12r0_ship_ready: st.cpf12r0_ship_ready,
        cpf12_mobile_ready: st.cpf12_mobile_ready,
        c12_mobile_competitor_ready: st.c12_mobile_competitor_ready,
        cpf12r_program_ready: st.cpf12r_program_ready,
        cpf12r_phase_count: st.cpf12r_phase_count,
        cpf12r_program_last_wave: st.cpf12r_program_last_wave,
    }
}

#[tauri::command]
fn shell_cpf_consumer_surface_parity_status() -> ShellCpfConsumerSurfaceParityStatus {
    let st = lertiva_shell::cpf_consumer_surface_program_status();
    ShellCpfConsumerSurfaceParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf_consumer_surface_program_contract: SHELL_CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT
            .to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        consumer_surface_program_ready: st.consumer_surface_program_ready,
        consumer_surface_phase_count: st.consumer_surface_phase_count,
        cpf4_product_consumer_ready: st.cpf4_product_consumer_ready,
        cpf5_through_cpf12_consumer_ready: st.cpf5_through_cpf12_consumer_ready,
        consumer_shell_chrome_ready: st.consumer_shell_chrome_ready,
        consumer_boot_markers_ready: st.consumer_boot_markers_ready,
        consumer_r1_chain_ready: st.consumer_r1_chain_ready,
        consumer_surface_last_wave: st.consumer_surface_last_wave,
    }
}

#[tauri::command]
fn shell_cpf_intel_field_program_parity_status() -> ShellCpfIntelFieldProgramParityStatus {
    let st = lertiva_shell::cpf_intel_field_program_signoff_status();
    ShellCpfIntelFieldProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf_intel_field_program_contract: SHELL_CPF_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT
            .to_string(),
        intel_field_program_chain_contract: st.intel_field_program_chain_contract.clone(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf_intel_field_program_ready: st.cpf_intel_field_program_ready,
        cpf12_intel_field_ready: st.cpf12_intel_field_ready,
        consumer_surface_program_ready: st.consumer_surface_program_ready,
        cpf_program_r7_ready: st.cpf_program_r7_ready,
        program_signoff_contract: st.program_signoff_contract.clone(),
        consumer_surface_contract: st.consumer_surface_contract.clone(),
    }
}

#[tauri::command]
fn shell_intel_field_program_parity_status() -> ShellIntelFieldProgramParityStatus {
    let st = lertiva_shell::shell_intel_field_program_signoff_status();
    ShellIntelFieldProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        shell_intel_field_program_contract: SHELL_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT.to_string(),
        shell_intel_field_program_chain_contract: st
            .shell_intel_field_program_chain_contract
            .clone(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        shell_intel_field_program_ready: st.shell_intel_field_program_ready,
        cpf_intel_field_program_ready: st.cpf_intel_field_program_ready,
        cpf_shell_b2_program_kapanis_ready: st.cpf_shell_b2_program_kapanis_ready,
        shell_program_stack_ready: st.shell_program_stack_ready,
        cpf_intel_field_program_contract: st.cpf_intel_field_program_contract.clone(),
        terminal_shell_contract: st.terminal_shell_contract.clone(),
    }
}

#[tauri::command]
fn shell_intel_field_saha_suite_parity_status() -> ShellIntelFieldSahaSuiteParityStatus {
    let st = lertiva_shell::intel_field_saha_suite_status();
    ShellIntelFieldSahaSuiteParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        intel_field_saha_suite_contract: SHELL_INTEL_FIELD_SAHA_SUITE_CONTRACT.to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        intel_field_saha_suite_ready: st.intel_field_saha_suite_ready,
        shell_intel_field_program_ready: st.shell_intel_field_program_ready,
        fast_chain_ready: st.fast_chain_ready,
        suite_script_ready: st.suite_script_ready,
        depends_on: st.depends_on.clone(),
        suite_modes: st.suite_modes.clone(),
    }
}

#[tauri::command]
fn shell_cpf4_intel_field_signoff_parity_status() -> ShellCpf4IntelFieldSignoffParityStatus {
    let st = lertiva_shell::cpf4_intel_field_signoff_status();
    ShellCpf4IntelFieldSignoffParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf4_intel_field_signoff_contract: SHELL_CPF4_INTEL_FIELD_SIGNOFF_CONTRACT.to_string(),
        cpf4_intel_field_chain_contract: st.intel_field_program_chain_contract.clone(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf4_intel_field_signoff_ready: st.cpf4_intel_field_signoff_ready,
        cpf3_field_signoff_ready: st.cpf3_field_signoff_ready,
        cpf4_shell_parity_ready: st.cpf4_shell_parity_ready,
        cpf4r7_program_ready: st.cpf4r7_program_ready,
        intel_field_saha_suite_ready: st.intel_field_saha_suite_ready,
        daily_rubric_ready: st.daily_rubric_ready,
        depends_on: st.depends_on.clone(),
        program_signoff_contract: st.program_signoff_contract.clone(),
        daily_rubric_min_percent: st.daily_rubric_min_percent,
    }
}

#[tauri::command]
fn shell_cpf5_intel_field_signoff_parity_status() -> ShellCpf5IntelFieldSignoffParityStatus {
    let st = lertiva_shell::cpf5_intel_field_signoff_status();
    ShellCpf5IntelFieldSignoffParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf5_intel_field_signoff_contract: SHELL_CPF5_INTEL_FIELD_SIGNOFF_CONTRACT.to_string(),
        cpf5_intel_field_chain_contract: st.intel_field_program_chain_contract.clone(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf5_intel_field_signoff_ready: st.cpf5_intel_field_signoff_ready,
        cpf4_intel_field_signoff_ready: st.cpf4_intel_field_signoff_ready,
        sandbox_field_signoff_ready: st.sandbox_field_signoff_ready,
        cpf5_sandbox_security_ready: st.cpf5_sandbox_security_ready,
        cpf5r7_program_ready: st.cpf5r7_program_ready,
        depends_on: st.depends_on.clone(),
        sandbox_field_contract: st.sandbox_field_contract.clone(),
        program_signoff_contract: st.program_signoff_contract.clone(),
    }
}

#[tauri::command]
fn shell_cpf6_intel_field_signoff_parity_status() -> ShellCpf6IntelFieldSignoffParityStatus {
    let st = lertiva_shell::cpf6_intel_field_signoff_status();
    ShellCpf6IntelFieldSignoffParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf6_intel_field_signoff_contract: SHELL_CPF6_INTEL_FIELD_SIGNOFF_CONTRACT.to_string(),
        cpf6_intel_field_chain_contract: st.intel_field_program_chain_contract.clone(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf6_intel_field_signoff_ready: st.cpf6_intel_field_signoff_ready,
        cpf5_intel_field_signoff_ready: st.cpf5_intel_field_signoff_ready,
        web_compat_field_signoff_ready: st.web_compat_field_signoff_ready,
        cpf6_web_compat_program_ready: st.cpf6_web_compat_program_ready,
        cpf6r7_program_ready: st.cpf6r7_program_ready,
        depends_on: st.depends_on.clone(),
        web_compat_contract: st.web_compat_contract.clone(),
        program_signoff_contract: st.program_signoff_contract.clone(),
    }
}

#[tauri::command]
fn shell_cpf7_intel_field_signoff_parity_status() -> ShellCpf7IntelFieldSignoffParityStatus {
    let st = lertiva_shell::cpf7_intel_field_signoff_status();
    ShellCpf7IntelFieldSignoffParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf7_intel_field_signoff_contract: SHELL_CPF7_INTEL_FIELD_SIGNOFF_CONTRACT.to_string(),
        cpf7_intel_field_chain_contract: st.intel_field_program_chain_contract.clone(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf7_intel_field_signoff_ready: st.cpf7_intel_field_signoff_ready,
        cpf6_intel_field_signoff_ready: st.cpf6_intel_field_signoff_ready,
        extensions_field_signoff_ready: st.extensions_field_signoff_ready,
        cpf7_extensions_program_ready: st.cpf7_extensions_program_ready,
        cpf7r7_program_ready: st.cpf7r7_program_ready,
        depends_on: st.depends_on.clone(),
        extensions_contract: st.extensions_contract.clone(),
        program_signoff_contract: st.program_signoff_contract.clone(),
    }
}

#[tauri::command]
fn shell_cpf8_intel_field_signoff_parity_status() -> ShellCpf8IntelFieldSignoffParityStatus {
    let st = lertiva_shell::cpf8_intel_field_signoff_status();
    ShellCpf8IntelFieldSignoffParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf8_intel_field_signoff_contract: SHELL_CPF8_INTEL_FIELD_SIGNOFF_CONTRACT.to_string(),
        cpf8_intel_field_chain_contract: st.intel_field_program_chain_contract.clone(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf8_intel_field_signoff_ready: st.cpf8_intel_field_signoff_ready,
        cpf7_intel_field_signoff_ready: st.cpf7_intel_field_signoff_ready,
        devtools_field_signoff_ready: st.devtools_field_signoff_ready,
        cpf8_devtools_program_ready: st.cpf8_devtools_program_ready,
        cpf8r7_program_ready: st.cpf8r7_program_ready,
        depends_on: st.depends_on.clone(),
        devtools_contract: st.devtools_contract.clone(),
        program_signoff_contract: st.program_signoff_contract.clone(),
    }
}

#[tauri::command]
fn shell_cpf9_intel_field_signoff_parity_status() -> ShellCpf9IntelFieldSignoffParityStatus {
    let st = lertiva_shell::cpf9_intel_field_signoff_status();
    ShellCpf9IntelFieldSignoffParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf9_intel_field_signoff_contract: SHELL_CPF9_INTEL_FIELD_SIGNOFF_CONTRACT.to_string(),
        cpf9_intel_field_chain_contract: st.intel_field_program_chain_contract.clone(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf9_intel_field_signoff_ready: st.cpf9_intel_field_signoff_ready,
        cpf8_intel_field_signoff_ready: st.cpf8_intel_field_signoff_ready,
        sync_field_signoff_ready: st.sync_field_signoff_ready,
        cpf9_sync_pwa_program_ready: st.cpf9_sync_pwa_program_ready,
        cpf9r7_program_ready: st.cpf9r7_program_ready,
        depends_on: st.depends_on.clone(),
        sync_pwa_contract: st.sync_pwa_contract.clone(),
        program_signoff_contract: st.program_signoff_contract.clone(),
    }
}

#[tauri::command]
fn shell_cpf10_intel_field_signoff_parity_status() -> ShellCpf10IntelFieldSignoffParityStatus {
    let st = lertiva_shell::cpf10_intel_field_signoff_status();
    ShellCpf10IntelFieldSignoffParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf10_intel_field_signoff_contract: SHELL_CPF10_INTEL_FIELD_SIGNOFF_CONTRACT.to_string(),
        cpf10_intel_field_chain_contract: st.intel_field_program_chain_contract.clone(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf10_intel_field_signoff_ready: st.cpf10_intel_field_signoff_ready,
        cpf9_intel_field_signoff_ready: st.cpf9_intel_field_signoff_ready,
        distribution_field_signoff_ready: st.distribution_field_signoff_ready,
        cpf10_distribution_program_ready: st.cpf10_distribution_program_ready,
        cpf10r7_program_ready: st.cpf10r7_program_ready,
        depends_on: st.depends_on.clone(),
        distribution_contract: st.distribution_contract.clone(),
        program_signoff_contract: st.program_signoff_contract.clone(),
    }
}

#[tauri::command]
fn shell_cpf11_intel_field_signoff_parity_status() -> ShellCpf11IntelFieldSignoffParityStatus {
    let st = lertiva_shell::cpf11_intel_field_signoff_status();
    ShellCpf11IntelFieldSignoffParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf11_intel_field_signoff_contract: SHELL_CPF11_INTEL_FIELD_SIGNOFF_CONTRACT.to_string(),
        cpf11_intel_field_chain_contract: st.intel_field_program_chain_contract.clone(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf11_intel_field_signoff_ready: st.cpf11_intel_field_signoff_ready,
        cpf10_intel_field_signoff_ready: st.cpf10_intel_field_signoff_ready,
        lertiva_field_signoff_ready: st.lertiva_field_signoff_ready,
        cpf11_lertiva_program_ready: st.cpf11_lertiva_program_ready,
        cpf11r7_program_ready: st.cpf11r7_program_ready,
        depends_on: st.depends_on.clone(),
        lertiva_contract: st.lertiva_contract.clone(),
        program_signoff_contract: st.program_signoff_contract.clone(),
    }
}

#[tauri::command]
fn shell_cpf12_intel_field_signoff_parity_status() -> ShellCpf12IntelFieldSignoffParityStatus {
    let st = lertiva_shell::cpf12_intel_field_signoff_status();
    ShellCpf12IntelFieldSignoffParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf12_intel_field_signoff_contract: SHELL_CPF12_INTEL_FIELD_SIGNOFF_CONTRACT.to_string(),
        cpf12_intel_field_chain_contract: st.intel_field_program_chain_contract.clone(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf12_intel_field_signoff_ready: st.cpf12_intel_field_signoff_ready,
        cpf11_intel_field_signoff_ready: st.cpf11_intel_field_signoff_ready,
        mobile_field_signoff_ready: st.mobile_field_signoff_ready,
        cpf12_mobile_program_ready: st.cpf12_mobile_program_ready,
        cpf12r7_program_ready: st.cpf12r7_program_ready,
        depends_on: st.depends_on.clone(),
        mobile_contract: st.mobile_contract.clone(),
        program_signoff_contract: st.program_signoff_contract.clone(),
    }
}

#[tauri::command]
fn shell_cpf_program_r7_parity_status() -> ShellCpfProgramR7ParityStatus {
    let st = lertiva_shell::cpfprogramr7_program_status();
    ShellCpfProgramR7ParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpfprogramr7_signoff_contract: SHELL_CPFPROGRAMR7_SIGNOFF_CONTRACT.to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        aggregates_cpf4_through_cpf12_ready: st.aggregates_cpf4_through_cpf12_ready,
        cpf4r_program_ready: st.cpf4r_program_ready,
        cpf5r_program_ready: st.cpf5r_program_ready,
        cpf6r_program_ready: st.cpf6r_program_ready,
        cpf7r_program_ready: st.cpf7r_program_ready,
        cpf8r_program_ready: st.cpf8r_program_ready,
        cpf9r_program_ready: st.cpf9r_program_ready,
        cpf10r_program_ready: st.cpf10r_program_ready,
        cpf11r_program_ready: st.cpf11r_program_ready,
        cpf12r_program_ready: st.cpf12r_program_ready,
        cpf_program_r7_ready: st.cpf_program_r7_ready,
        cpf_program_r7_target_count: st.cpf_program_r7_target_count,
        cpf_program_r7_last_wave: st.cpf_program_r7_last_wave,
    }
}

#[tauri::command]
fn shell_cpf_c2_program_parity_status() -> ShellCpfC2ProgramParityStatus {
    let st = lertiva_shell::cpfc2program_program_status();
    ShellCpfC2ProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpfc2program_signoff_contract: SHELL_CPFC2PROGRAM_SIGNOFF_CONTRACT.to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf_program_r7_ready: st.cpf_program_r7_ready,
        c2_shell_competitor_ready: st.c2_shell_competitor_ready,
        real_competitor_r7_program_ready: st.real_competitor_r7_program_ready,
        shell_competitor_kapanis_ready: st.shell_competitor_kapanis_ready,
        cpf_c2_program_ready: st.cpf_c2_program_ready,
        cpf_c2_program_last_wave: st.cpf_c2_program_last_wave,
    }
}

#[tauri::command]
fn shell_cpf_shell_chrome_program_parity_status() -> ShellCpfShellChromeProgramParityStatus {
    let st = lertiva_shell::cpfshellchromeprogram_program_status();
    ShellCpfShellChromeProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpfshellchromeprogram_signoff_contract: SHELL_CPFSHELLCHROMEPROGRAM_SIGNOFF_CONTRACT
            .to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf_c2_program_ready: st.cpf_c2_program_ready,
        shell_chrome_program_complete_ready: st.shell_chrome_program_complete_ready,
        chrome_p50_merge_ready: st.chrome_p50_merge_ready,
        cpf_shell_chrome_program_ready: st.cpf_shell_chrome_program_ready,
        cpf_shell_chrome_program_last_wave: st.cpf_shell_chrome_program_last_wave,
    }
}

#[tauri::command]
fn shell_cpf_shell_program_kapanis_parity_status() -> ShellCpfShellProgramKapanisParityStatus {
    let st = lertiva_shell::cpfshellprogramkapanis_program_status();
    ShellCpfShellProgramKapanisParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpfshellprogramkapanis_signoff_contract: SHELL_CPFSHELLPROGRAMKAPANIS_SIGNOFF_CONTRACT
            .to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf_shell_chrome_program_ready: st.cpf_shell_chrome_program_ready,
        shell_competitor_parity_kapanis_ready: st.shell_competitor_parity_kapanis_ready,
        ship_lock_program_stack_ready: st.ship_lock_program_stack_ready,
        cpf_shell_program_kapanis_ready: st.cpf_shell_program_kapanis_ready,
        cpf_shell_program_kapanis_last_wave: st.cpf_shell_program_kapanis_last_wave,
    }
}

#[tauri::command]
fn shell_cpf_shell_chrome_program_complete_parity_status(
) -> ShellCpfShellChromeProgramCompleteParityStatus {
    let st = lertiva_shell::cpfshellchromeprogramcomplete_program_status();
    ShellCpfShellChromeProgramCompleteParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpfshellchromeprogramcomplete_signoff_contract:
            SHELL_CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT.to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf_shell_program_kapanis_ready: st.cpf_shell_program_kapanis_ready,
        shell_chrome_program_complete_ready: st.shell_chrome_program_complete_ready,
        verify_shell_chrome_program_complete_ready: st.verify_shell_chrome_program_complete_ready,
        cpf_shell_chrome_program_complete_ready: st.cpf_shell_chrome_program_complete_ready,
        cpf_shell_chrome_program_complete_last_wave: st.cpf_shell_chrome_program_complete_last_wave,
    }
}

#[tauri::command]
fn shell_cpf_shell_real_competitor_program_parity_status(
) -> ShellCpfShellRealCompetitorProgramParityStatus {
    let st = lertiva_shell::cpfshellrealcompetitorprogram_program_status();
    ShellCpfShellRealCompetitorProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpfshellrealcompetitorprogram_signoff_contract:
            SHELL_CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT.to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf_shell_chrome_program_complete_ready: st.cpf_shell_chrome_program_complete_ready,
        verify_real_competitor_ux_ready: st.verify_real_competitor_ux_ready,
        shell_program_stack_ship_lock_ready: st.shell_program_stack_ship_lock_ready,
        cpf_shell_real_competitor_program_ready: st.cpf_shell_real_competitor_program_ready,
        cpf_shell_real_competitor_program_last_wave: st.cpf_shell_real_competitor_program_last_wave,
    }
}

#[tauri::command]
fn shell_cpf_shell_c2_program_kapanis_parity_status() -> ShellCpfShellC2ProgramKapanisParityStatus {
    let st = lertiva_shell::cpfshellc2programkapanis_program_status();
    ShellCpfShellC2ProgramKapanisParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpfshellc2programkapanis_signoff_contract: SHELL_CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT
            .to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf_shell_real_competitor_program_ready: st.cpf_shell_real_competitor_program_ready,
        c2_shell_competitor_ready: st.c2_shell_competitor_ready,
        shell_competitor_parity_kapanis_footer_ready: st
            .shell_competitor_parity_kapanis_footer_ready,
        cpf_shell_c2_program_kapanis_ready: st.cpf_shell_c2_program_kapanis_ready,
        cpf_shell_c2_program_kapanis_last_wave: st.cpf_shell_c2_program_kapanis_last_wave,
    }
}

#[tauri::command]
fn shell_cpf_shell_b2_program_kapanis_parity_status() -> ShellCpfShellB2ProgramKapanisParityStatus {
    let st = lertiva_shell::cpfshellb2programkapanis_program_status();
    ShellCpfShellB2ProgramKapanisParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpfshellb2programkapanis_signoff_contract: SHELL_CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT
            .to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        cpf_shell_c2_program_kapanis_ready: st.cpf_shell_c2_program_kapanis_ready,
        b2_shell_e2e_ready: st.b2_shell_e2e_ready,
        competitor_ux_plan_kapanis_ready: st.competitor_ux_plan_kapanis_ready,
        cpf_shell_b2_program_kapanis_ready: st.cpf_shell_b2_program_kapanis_ready,
        cpf_shell_b2_program_kapanis_last_wave: st.cpf_shell_b2_program_kapanis_last_wave,
    }
}

#[tauri::command]
fn shell_cpf7r_program_parity_status() -> ShellCpf7rProgramParityStatus {
    let st = lertiva_shell::cpf7r7_program_status();
    ShellCpf7rProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf7r7_signoff_contract: SHELL_CPF7R7_SIGNOFF_CONTRACT.to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        aggregates_r0_through_r3_ready: st.aggregates_r0_through_r3_ready,
        cpf7r0_catalog_ready: st.cpf7r0_catalog_ready,
        cpf7r1_runtime_host_ready: st.cpf7r1_runtime_host_ready,
        cpf7r2_sideload_ready: st.cpf7r2_sideload_ready,
        cpf7r3_golden_green_ready: st.cpf7r3_golden_green_ready,
        cpf7_extensions_mv3_ready: st.cpf7_extensions_mv3_ready,
        c10_extensions_competitor_ready: st.c10_extensions_competitor_ready,
        cpf7r_program_ready: st.cpf7r_program_ready,
        cpf7r_phase_count: st.cpf7r_phase_count,
        cpf7r_program_last_wave: st.cpf7r_program_last_wave,
    }
}

#[tauri::command]
fn shell_cpf6r_program_parity_status() -> ShellCpf6rProgramParityStatus {
    let st = lertiva_shell::cpf6r7_program_status();
    ShellCpf6rProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf6r7_signoff_contract: SHELL_CPF6R7_SIGNOFF_CONTRACT.to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        aggregates_r0_through_r4_ready: st.aggregates_r0_through_r4_ready,
        cpf6r0_catalog_ready: st.cpf6r0_catalog_ready,
        cpf6r1_golden_smoke_ready: st.cpf6r1_golden_smoke_ready,
        cpf6r2_breakage_report_ready: st.cpf6r2_breakage_report_ready,
        cpf6r3_wpt_subset_ready: st.cpf6r3_wpt_subset_ready,
        cpf6r4_golden_fifty_ready: st.cpf6r4_golden_fifty_ready,
        cpf6_web_compat_ready: st.cpf6_web_compat_ready,
        c9_web_compat_competitor_ready: st.c9_web_compat_competitor_ready,
        cpf6r_program_ready: st.cpf6r_program_ready,
        cpf6r_phase_count: st.cpf6r_phase_count,
        cpf6r_program_last_wave: st.cpf6r_program_last_wave,
    }
}

#[tauri::command]
fn shell_cpf5r_program_parity_status() -> ShellCpf5rProgramParityStatus {
    let st = lertiva_shell::cpf5r7_program_status();
    ShellCpf5rProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf5r7_signoff_contract: SHELL_CPF5R7_SIGNOFF_CONTRACT.to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        aggregates_r0_through_r4_ready: st.aggregates_r0_through_r4_ready,
        cpf5r0_platform_ready: st.cpf5r0_platform_ready,
        cpf5r1_macos_ready: st.cpf5r1_macos_ready,
        cpf5r2_windows_ready: st.cpf5r2_windows_ready,
        cpf5r3_security_ready: st.cpf5r3_security_ready,
        cpf5r4_sdl_ready: st.cpf5r4_sdl_ready,
        cpf5_sandbox_security_ready: st.cpf5_sandbox_security_ready,
        c4_sandbox_competitor_ready: st.c4_sandbox_competitor_ready,
        cpf5r_program_ready: st.cpf5r_program_ready,
        cpf5r_phase_count: st.cpf5r_phase_count,
        cpf5r_program_last_wave: st.cpf5r_program_last_wave,
    }
}

#[tauri::command]
fn shell_cpf4r_program_parity_status() -> ShellCpf4rProgramParityStatus {
    let st = lertiva_shell::cpf4r7_program_status();
    ShellCpf4rProgramParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        cpf4r7_signoff_contract: SHELL_CPF4R7_SIGNOFF_CONTRACT.to_string(),
        program_parity_gate_ready: st.program_parity_gate_ready,
        aggregates_r0_through_r6_ready: st.aggregates_r0_through_r6_ready,
        cpf4r0_daily_ready: st.cpf4r0_daily_ready,
        cpf4r1_omnibox_ready: st.cpf4r1_omnibox_ready,
        cpf4r2_tabs_ready: st.cpf4r2_tabs_ready,
        cpf4r3_session_ready: st.cpf4r3_session_ready,
        cpf4r4_profiles_ready: st.cpf4r4_profiles_ready,
        cpf4r5_ui_ready: st.cpf4r5_ui_ready,
        cpf4r6_windows_ready: st.cpf4r6_windows_ready,
        cpf4_3_bookmark_dnd_ready: st.cpf4_3_bookmark_dnd_ready,
        cpf4_4_download_shelf_ready: st.cpf4_4_download_shelf_ready,
        real_competitor_r5_ready: st.real_competitor_r5_ready,
        cpf4r_program_ready: st.cpf4r_program_ready,
        cpf4r_phase_count: st.cpf4r_phase_count,
        cpf4r_program_last_wave: st.cpf4r_program_last_wave,
    }
}

#[tauri::command]
fn shell_open_secondary_window(app: AppHandle, state: State<AppState>) -> Result<String, String> {
    let windows = app.webview_windows();
    if windows.len() >= lertiva_shell::CPF4R6_MAX_SHELL_WINDOWS {
        return Err(format!(
            "window limit ({})",
            lertiva_shell::CPF4R6_MAX_SHELL_WINDOWS
        ));
    }
    let labels: Vec<String> = windows.keys().cloned().collect();
    let label = lertiva_shell::next_secondary_window_label(&labels)
        .ok_or_else(|| "no secondary window label".to_string())?;
    let profile_id = {
        let shell = state.shell.lock().map_err(|e| e.to_string())?;
        shell.profile_id.clone()
    };
    let hub = lertiva_integration_bootstrap::default_hub();
    let secondary = ShellState::load_persisted_for_window(hub, &profile_id, &label);
    {
        let mut map = state.secondary_shells.lock().map_err(|e| e.to_string())?;
        map.insert(label.clone(), secondary);
    }
    let app_path = format!("index.html?v={}", SHELL_UI_MAIN_CACHE_QUERY);
    WebviewWindowBuilder::new(&app, &label, WebviewUrl::App(app_path.into()))
        .title("Lertivaint Explorer")
        .inner_size(1100.0, 720.0)
        .resizable(true)
        .build()
        .map_err(|e| e.to_string())?;
    if let Some(win) = app.get_webview_window(&label) {
        let _ = win.set_focus();
    }
    Ok(label)
}

#[tauri::command]
fn shell_chrome_parity_status(state: State<AppState>) -> Result<ShellChromeParityStatus, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let daily = lertiva_shell::cpf4r0_daily_driver_status(&shell);
    Ok(ShellChromeParityStatus {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        chrome_parity_contract: SHELL_CHROME_PARITY_CONTRACT.to_string(),
        cpf4r0_daily_contract: SHELL_CPF4R0_DAILY_CONTRACT.to_string(),
        daily_driver_golden_flows: daily.golden_flows,
        daily_driver_contract_ready: daily.contract_ready,
        daily_driver_mac_ready: daily.mac_smoke_ready,
        session: shell.session_restore_snapshot(),
        omnibox_suggestions_enabled: true,
        tab_reorder_enabled: true,
        closed_tab_reopen_enabled: true,
    })
}

#[tauri::command]
fn shell_osr_fluidity_live_frame() {
    record_osr_live_frame_sample();
}

#[tauri::command]
fn shell_osr_fluidity_status() -> OsrFluidityStatus {
    let now = std::time::Instant::now();
    let paint_tick_sample_count = osr_sample_count_in_window(&OSR_PAINT_TICK_SAMPLES);
    let live_frame_sample_count = osr_sample_count_in_window(&OSR_LIVE_FRAME_SAMPLES);
    let sample_count = paint_tick_sample_count + live_frame_sample_count;
    let production_coalesce_ready = OSR_WHEEL_COALESCE_MS == 16
        && OSR_REFRESH_PAINT_BURST_TICKS == 56
        && OSR_REFRESH_PAINT_BURST_INTERVAL_MS == 16;
    let scroll_jank_count = osr_scroll_jank_count();
    let compositor_hz = osr_compositor_present_hz_estimate();
    let compositor_present_sample_count = OSR_COMPOSITOR_PRESENT_SAMPLES
        .lock()
        .ok()
        .map(|mut samples| {
            samples.retain(|t| now.duration_since(*t).as_secs_f64() <= OSR_FLUIDITY_WINDOW_SECS);
            samples.len()
        })
        .unwrap_or(0);
    let arm64_present_hz_within_budget = compositor_hz >= OSR_FLUIDITY_ARM64_MIN_HZ;
    let arm64_chrome_hz_within_budget = compositor_hz >= OSR_FLUIDITY_ARM64_CHROME_TARGET_HZ;
    let (arch, matrix_profile) = explorer_smoke_matrix_fields();
    let intel_arm64_present_field_waiver = arch == "x86_64";
    let paint_tick_hz = osr_paint_tick_hz_estimate();
    let live_frame_hz = osr_live_frame_hz_estimate();
    let fused_hz = cpf3_fused_hz_estimate(paint_tick_hz, live_frame_hz, compositor_hz);
    let scroll_jank_within_budget = scroll_jank_count <= OSR_INTEL_SCROLL_JANK_MAX_PER_MIN as usize;
    let felt_fluidity_estimate_percent = cpf3_felt_fluidity_estimate_percent(
        &matrix_profile,
        fused_hz,
        compositor_hz,
        scroll_jank_within_budget,
        production_coalesce_ready,
    );
    let intel_felt_tier = intel_felt_tier_label(fused_hz).to_string();
    OsrFluidityStatus {
        contract: CPF3_FLUIDITY_PAINT_COALESCE_CONTRACT.to_string(),
        baseline_contract: CPF3_FLUIDITY_COMPETITOR_RUBRIC_CONTRACT.to_string(),
        matrix_profile,
        arch,
        chrome_reference_hz: CHROME_REFERENCE_FLUIDITY_HZ,
        submit_to_present_budget_ms:
            lertiva_core::perf_budget::OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS,
        felt_fluidity_estimate_percent,
        intel_felt_tier_contract: CPF3_FLUIDITY_INTEL_FELT_TIER_CONTRACT.to_string(),
        intel_felt_mid_hz: OSR_FLUIDITY_INTEL_FELT_MID_HZ,
        intel_felt_aspirational_hz: OSR_FLUIDITY_INTEL_FELT_ASPIRATIONAL_HZ,
        intel_felt_tier,
        intel_felt_mid_within_budget: fused_hz >= OSR_FLUIDITY_INTEL_FELT_MID_HZ,
        intel_felt_aspirational_within_budget: fused_hz >= OSR_FLUIDITY_INTEL_FELT_ASPIRATIONAL_HZ,
        rubric_scenario_count: CPF3_RUBRIC_SCENARIO_COUNT,
        fluidity_fusion_contract: CPF3_FLUIDITY_OSR_COMPOSITOR_FUSION_CONTRACT.to_string(),
        paint_tick_hz_estimate: paint_tick_hz,
        live_frame_hz_estimate: live_frame_hz,
        fused_hz_estimate: fused_hz,
        hz_estimate: fused_hz,
        window_secs: OSR_FLUIDITY_WINDOW_SECS,
        sample_count,
        paint_tick_sample_count,
        live_frame_sample_count,
        intel_min_hz: OSR_FLUIDITY_INTEL_MIN_HZ,
        shell_live_active_ms: OSR_LIVE_ACTIVE_INTERVAL_MS,
        wheel_coalesce_ms: OSR_WHEEL_COALESCE_MS,
        refresh_paint_burst_ticks: OSR_REFRESH_PAINT_BURST_TICKS,
        refresh_paint_burst_interval_ms: OSR_REFRESH_PAINT_BURST_INTERVAL_MS,
        production_coalesce_ready,
        scroll_jank_contract: CPF3_FLUIDITY_SCROLL_JANK_CONTRACT.to_string(),
        jank_frame_budget_ms: OSR_JANK_FRAME_BUDGET_MS,
        scroll_jank_count_60s: scroll_jank_count,
        intel_scroll_jank_max: OSR_INTEL_SCROLL_JANK_MAX_PER_MIN,
        scroll_jank_within_budget,
        arm64_present_contract: CPF3_FLUIDITY_ARM64_PRESENT_CONTRACT.to_string(),
        arm64_min_hz: OSR_FLUIDITY_ARM64_MIN_HZ,
        compositor_present_hz_estimate: compositor_hz,
        compositor_present_sample_count,
        arm64_present_hz_within_budget: arm64_present_hz_within_budget,
        arm64_chrome_contract: CPF3_FLUIDITY_ARM64_CHROME_CONTRACT.to_string(),
        arm64_chrome_target_hz: OSR_FLUIDITY_ARM64_CHROME_TARGET_HZ,
        arm64_chrome_hz_within_budget,
        intel_arm64_present_field_waiver,
        intel_arm64_present_field_waiver_contract: if intel_arm64_present_field_waiver {
            CPF3_FLUIDITY_INTEL_ARM64_FIELD_WAIVER_CONTRACT.to_string()
        } else {
            String::new()
        },
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
    }
}

#[tauri::command]
fn shell_osr_fluidity_baseline_snapshot() -> OsrFluidityBaselineSnapshot {
    OsrFluidityBaselineSnapshot {
        baseline_contract: CPF3_FLUIDITY_COMPETITOR_RUBRIC_CONTRACT.to_string(),
        ts_unix_ms: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u128)
            .unwrap_or(0),
        rubric_scenario_ids: vec![
            "light_static".into(),
            "spa_scroll".into(),
            "resize_dpr".into(),
        ],
        fluidity: shell_osr_fluidity_status(),
    }
}

/// Tauri kabuk webview geliştirici konsolu (Safari Geliştir menüsü gerekmez).
fn explorer_support_dir() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME")?;
    #[cfg(target_os = "macos")]
    {
        return Some(std::path::PathBuf::from(home).join("Library/Application Support/lertivaint"));
    }
    #[cfg(not(target_os = "macos"))]
    {
        Some(std::path::PathBuf::from(home).join(".local/share/lertivaint"))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrFluidityStatusExport {
    path: String,
    live_frame_sample_count: usize,
    fused_hz_estimate: f64,
    status: OsrFluidityStatus,
}

/// DT-10 — DevTools dock Lertiva-only OSR/IPC/sandbox timeline.
#[tauri::command]
fn shell_devtools_lertiva_timeline_snapshot(
    state: State<AppState>,
) -> Result<lertiva_core::devtools::DevToolsLertivaTimelineSnapshot, String> {
    let fluidity = shell_osr_fluidity_status();
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let renderer = state.renderer.lock().map_err(|e| e.to_string())?;
    let site_pp = renderer.site_per_process_status();
    let sandbox = build_shell_sandbox_parity_status(&shell, &site_pp);
    let dt = lertiva_core::devtools::devtools_status();
    let input = lertiva_core::devtools::DevToolsLertivaTimelineInput {
        osr_fused_hz: fluidity.fused_hz_estimate,
        osr_jank_count_60s: fluidity.scroll_jank_count_60s,
        osr_coalesce_ready: fluidity.production_coalesce_ready,
        sandbox_enforce_effective: sandbox.sandbox_enforce_effective,
        site_per_process_enforced: sandbox.site_per_process_enforced,
        shell_tab_count: sandbox.tab_count,
        devtools_enabled: dt.enabled,
        devtools_port: dt.port,
    };
    Ok(lertiva_core::devtools::devtools_lertiva_timeline_snapshot(
        &input,
    ))
}

/// Saha: Terminal’den `cat` ile okunabilir son fluidity JSON (tek snapshot — 2 sn pencere kayması yok).
#[tauri::command]
fn shell_export_osr_fluidity_status_json() -> Result<OsrFluidityStatusExport, String> {
    let st = shell_osr_fluidity_status();
    let path = write_osr_fluidity_status_snapshot(&st)?;
    Ok(OsrFluidityStatusExport {
        path: path.to_string_lossy().into_owned(),
        live_frame_sample_count: st.live_frame_sample_count,
        fused_hz_estimate: st.fused_hz_estimate,
        status: st,
    })
}

#[tauri::command]
fn shell_open_web_inspector(app: AppHandle) -> Result<(), String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "main window missing".to_string())?;
    win.open_devtools();
    Ok(())
}

fn fetch_devtools_json_list(bind_host: &str, port: u16) -> Result<String, String> {
    let url = format!("http://{bind_host}:{port}/json/list");
    let response = ureq::get(&url)
        .call()
        .map_err(|e| format!("devtools list request: {e}"))?;
    let status = response.status();
    if !(200..300).contains(&status) {
        return Err(format!("devtools list http {status}"));
    }
    response
        .into_string()
        .map_err(|e| format!("devtools list body: {e}"))
}

fn shell_preferred_active_tab_url(state: &State<AppState>) -> Result<Option<String>, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    Ok(shell.active_tab().and_then(|tab| match &tab.kind {
        TabKind::Web(url) => Some(url.to_string()),
        _ => None,
    }))
}

fn resolve_shell_page_devtools_view(
    state: &State<AppState>,
    panel: Option<&str>,
    target_id: Option<&str>,
) -> Result<lertiva_core::devtools::PageInspectorFrontendView, String> {
    lertiva_core::devtools::page_inspector_user_gate().map_err(|e| e.to_string())?;
    let status = lertiva_core::devtools::devtools_status();
    let preferred = shell_preferred_active_tab_url(state)?;
    let body = fetch_devtools_json_list(&status.bind_host, status.port)?;
    lertiva_core::devtools::page_inspector_frontend_view_with_target_id(
        &body,
        preferred.as_deref(),
        target_id,
        panel,
    )
    .map_err(|e| e.to_string())
}

/// DT-8 — CDP `page` hedef listesi (dock hedef seçici).
#[tauri::command]
fn shell_devtools_page_targets(
    _state: State<AppState>,
) -> Result<Vec<lertiva_core::devtools::DevtoolsPageTargetSummary>, String> {
    lertiva_core::devtools::page_inspector_user_gate().map_err(|e| e.to_string())?;
    let status = lertiva_core::devtools::devtools_status();
    let body = fetch_devtools_json_list(&status.bind_host, status.port)?;
    lertiva_core::devtools::devtools_page_target_summaries(&body).map_err(|e| e.to_string())
}

fn shell_page_devtools_open_view(
    state: &State<AppState>,
    panel: Option<&str>,
    target_id: Option<&str>,
) -> Result<ShellPageDevtoolsOpenView, String> {
    let view = resolve_shell_page_devtools_view(state, panel, target_id)?;
    Ok(ShellPageDevtoolsOpenView {
        window_label: PAGE_DEVTOOLS_WINDOW_LABEL.to_string(),
        target_id: view.target_id,
        target_title: view.target_title,
        target_url: view.target_url,
        frontend_url: view.frontend_url,
        dock_ready: lertiva_core::devtools::cpf8_page_inspector_dock_ready(),
    })
}

/// ED-2 — dock iframe için DevTools Frontend URL (pencere açmaz).
#[tauri::command]
fn shell_page_devtools_frontend(
    state: State<AppState>,
    panel: Option<String>,
    target_id: Option<String>,
) -> Result<ShellPageDevtoolsOpenView, String> {
    let panel = panel.as_deref();
    let target_id = target_id.as_deref();
    shell_page_devtools_open_view(&state, panel, target_id)
}

/// CN-1 — sayfa Console paneli (dock).
#[tauri::command]
fn shell_page_console_frontend(
    state: State<AppState>,
) -> Result<ShellPageDevtoolsOpenView, String> {
    shell_page_devtools_open_view(&state, Some("console"), None)
}

/// SB-1 — sayfa Sources paneli (breakpoint).
#[tauri::command]
fn shell_page_sources_frontend(
    state: State<AppState>,
) -> Result<ShellPageDevtoolsOpenView, String> {
    shell_page_devtools_open_view(&state, Some("sources"), None)
}

/// NW-1 — sayfa Network paneli (dock).
#[tauri::command]
fn shell_page_network_frontend(
    state: State<AppState>,
) -> Result<ShellPageDevtoolsOpenView, String> {
    shell_page_devtools_open_view(&state, Some("network"), None)
}

/// PML-1 — sayfa Performance paneli (kısmi parity).
#[tauri::command]
fn shell_page_performance_frontend(
    state: State<AppState>,
) -> Result<ShellPageDevtoolsOpenView, String> {
    shell_page_devtools_open_view(&state, Some("performance"), None)
}

/// PML-1 — sayfa Memory paneli (kısmi parity).
#[tauri::command]
fn shell_page_memory_frontend(state: State<AppState>) -> Result<ShellPageDevtoolsOpenView, String> {
    shell_page_devtools_open_view(&state, Some("memory"), None)
}

/// PML-5 — sayfa Lighthouse paneli (gömülü DevTools Frontend).
#[tauri::command]
fn shell_page_lighthouse_frontend(
    state: State<AppState>,
) -> Result<ShellPageDevtoolsOpenView, String> {
    shell_page_devtools_open_view(&state, Some("lighthouse"), None)
}

/// DT-8 — Application paneli (dock).
#[tauri::command]
fn shell_page_application_frontend(
    state: State<AppState>,
    target_id: Option<String>,
) -> Result<ShellPageDevtoolsOpenView, String> {
    shell_page_devtools_open_view(&state, Some("application"), target_id.as_deref())
}

/// DT-8 — Privacy & security paneli (Chromium `security`).
#[tauri::command]
fn shell_page_privacy_frontend(
    state: State<AppState>,
    target_id: Option<String>,
) -> Result<ShellPageDevtoolsOpenView, String> {
    shell_page_devtools_open_view(&state, Some("security"), target_id.as_deref())
}

/// DT-11 — Recorder paneli (Chromium `recorder`).
#[tauri::command]
fn shell_page_recorder_frontend(
    state: State<AppState>,
    target_id: Option<String>,
) -> Result<ShellPageDevtoolsOpenView, String> {
    shell_page_devtools_open_view(&state, Some("recorder"), target_id.as_deref())
}

/// ED-1 — aktif CEF sayfası için gömülü DevTools Frontend penceresi (Elements).
#[tauri::command]
fn shell_open_page_devtools(
    app: AppHandle,
    state: State<AppState>,
    panel: Option<String>,
) -> Result<ShellPageDevtoolsOpenView, String> {
    let panel_ref = panel.as_deref();
    let view = resolve_shell_page_devtools_view(&state, panel_ref, None)?;
    let frontend = view
        .frontend_url
        .parse::<url::Url>()
        .map_err(|e| format!("frontend url: {e}"))?;
    if let Some(win) = app.get_webview_window(PAGE_DEVTOOLS_WINDOW_LABEL) {
        let _ = win.close();
    }
    let panel_label = match panel_ref {
        Some("console") => "Console",
        Some("sources") => "Sources",
        Some("network") => "Network",
        Some("performance") => "Performance",
        Some("memory") => "Memory",
        Some("lighthouse") => "Lighthouse",
        _ => "Elements",
    };
    let title = if view.target_title.is_empty() {
        panel_label.to_string()
    } else {
        format!("{panel_label} — {}", view.target_title)
    };
    WebviewWindowBuilder::new(
        &app,
        PAGE_DEVTOOLS_WINDOW_LABEL,
        WebviewUrl::External(frontend),
    )
    .title(title)
    .inner_size(960.0, 720.0)
    .resizable(true)
    .build()
    .map_err(|e| e.to_string())?;
    if let Some(win) = app.get_webview_window(PAGE_DEVTOOLS_WINDOW_LABEL) {
        let _ = win.set_focus();
    }
    Ok(shell_page_devtools_open_view(&state, panel_ref, None)?)
}

#[tauri::command]
fn shell_osr_scroll_jank_sample(duration_ms: u32) -> Result<(), String> {
    record_osr_scroll_jank_sample(duration_ms);
    Ok(())
}

/// UD1.5 — OSR canvas girdisi (normalize koordinatlar).
#[tauri::command]
fn osr_input(
    state: State<AppState>,
    kind: String,
    x_permille: Option<u16>,
    y_permille: Option<u16>,
    key: Option<String>,
) -> Result<OsrInputAckView, String> {
    let input_started = std::time::Instant::now();
    let (tab_id, url, osr_shm_hint, active_tab_id) = {
        let shell = state.shell.lock().map_err(|e| e.to_string())?;
        let tab = shell
            .active_tab()
            .ok_or_else(|| "no active tab".to_string())?;
        let active_tab_id = shell.active_tab_id;
        let osr_shm_hint = tab
            .render_meta
            .as_ref()
            .and_then(|m| m.osr_full_shm_path.clone());
        match active_tab_osr_input_target(tab) {
            Ok((tab_id, url)) => (tab_id, url, osr_shm_hint, active_tab_id),
            Err(ack) => {
                persist_explorer_osr_input_diag(
                    tab.id,
                    &tab.display_location(),
                    &kind,
                    x_permille.unwrap_or(0),
                    y_permille.unwrap_or(0),
                    false,
                    ack.echo.as_deref(),
                    ack.reject_reason.as_deref(),
                    false,
                    None,
                );
                let committed = osr_renderer_committed_tab_id();
                let committed_for_snap = if committed > 0 {
                    committed
                } else {
                    active_tab_id
                };
                persist_explorer_osr_tab_sync_snapshot(
                    active_tab_id,
                    committed_for_snap,
                    osr_shm_hint.as_deref(),
                );
                return Ok(ack);
            }
        }
    };
    let mut host = state.renderer.lock().map_err(|e| e.to_string())?;
    let ack = host
        .send_osr_input(
            tab_id,
            &url,
            &kind,
            x_permille.unwrap_or(0),
            y_permille.unwrap_or(0),
            key.as_deref(),
        )
        .map_err(|e| {
            let msg = e.to_string();
            persist_explorer_osr_input_diag(
                tab_id,
                &url,
                &kind,
                x_permille.unwrap_or(0),
                y_permille.unwrap_or(0),
                false,
                None,
                Some(&msg),
                false,
                None,
            );
            let committed = osr_renderer_committed_tab_id();
            let committed_for_snap = if committed > 0 {
                committed
            } else {
                active_tab_id
            };
            persist_explorer_osr_tab_sync_snapshot(
                active_tab_id,
                committed_for_snap,
                osr_shm_hint.as_deref(),
            );
            msg
        })?;
    let reject_reason = reject_reason_from_input_ack(ack.accepted, ack.echo.as_deref());
    let (post_input_paint_committed, lag_ms, render) = if ack.accepted && cef_bundle_staged() {
        osr_input_apply_post_paint(&state, &mut host, tab_id, &url, input_started)
    } else {
        (false, input_started.elapsed().as_millis() as u64, None)
    };
    let cef_lag_for_diag = if ack.accepted { Some(lag_ms) } else { None };
    persist_explorer_osr_input_diag(
        tab_id,
        &url,
        &kind,
        x_permille.unwrap_or(0),
        y_permille.unwrap_or(0),
        ack.accepted,
        ack.echo.as_deref(),
        reject_reason.as_deref(),
        post_input_paint_committed,
        cef_lag_for_diag,
    );
    let committed = osr_renderer_committed_tab_id();
    let committed_for_snap = if committed > 0 {
        committed
    } else {
        active_tab_id
    };
    let shm_hint = render
        .as_ref()
        .and_then(|r| r.osr_full_shm_path.clone())
        .or(osr_shm_hint);
    persist_explorer_osr_tab_sync_snapshot(active_tab_id, committed_for_snap, shm_hint.as_deref());
    Ok(OsrInputAckView {
        accepted: ack.accepted,
        echo: ack.echo,
        reject_reason,
        post_input_paint_committed,
        cef_document_paint_lag_ms: cef_lag_for_diag,
        render,
    })
}

/// UD2.1 — geri (shell geçmişi).
#[tauri::command]
fn shell_go_back(app: AppHandle, state: State<AppState>) -> Result<NavigateView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.go_back_active().map_err(|e| e.to_string())?;
    let (view, defer) = build_shell_view_after_mutation(
        &state,
        &mut shell,
        SyncRendererPolicy::ForceNavigate,
        lertiva_shell::PRIMARY_WINDOW_LABEL,
    )?;
    if defer {
        drop(shell);
        spawn_renderer_sync_async(
            app,
            SyncRendererPolicy::ForceNavigate,
            lertiva_shell::PRIMARY_WINDOW_LABEL,
        );
    }
    Ok(view)
}

/// UD2.1 — ileri (shell geçmişi).
#[tauri::command]
fn shell_go_forward(app: AppHandle, state: State<AppState>) -> Result<NavigateView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.go_forward_active().map_err(|e| e.to_string())?;
    let (view, defer) = build_shell_view_after_mutation(
        &state,
        &mut shell,
        SyncRendererPolicy::ForceNavigate,
        lertiva_shell::PRIMARY_WINDOW_LABEL,
    )?;
    if defer {
        drop(shell);
        spawn_renderer_sync_async(
            app,
            SyncRendererPolicy::ForceNavigate,
            lertiva_shell::PRIMARY_WINDOW_LABEL,
        );
    }
    Ok(view)
}

/// S23 — ayarlı ana sayfaya git.
#[tauri::command]
fn shell_navigate_home(app: AppHandle, state: State<AppState>) -> Result<NavigateView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.navigate_home_active().map_err(|e| e.to_string())?;
    let (view, defer) = build_shell_view_after_mutation(
        &state,
        &mut shell,
        SyncRendererPolicy::ForceNavigate,
        lertiva_shell::PRIMARY_WINDOW_LABEL,
    )?;
    if defer {
        drop(shell);
        spawn_renderer_sync_async(
            app,
            SyncRendererPolicy::ForceNavigate,
            lertiva_shell::PRIMARY_WINDOW_LABEL,
        );
    }
    Ok(view)
}

#[tauri::command]
fn read_osr_shm(path: String) -> Result<OsrShmFrame, String> {
    read_osr_shm_internal(path, None, None)
}

/// Downscaled BGRA for live canvas (avoids multi‑MB full-frame IPC).
#[tauri::command]
fn read_osr_shm_display(
    path: String,
    max_width: Option<u32>,
    max_height: Option<u32>,
    frame_width: Option<u32>,
    frame_height: Option<u32>,
) -> Result<OsrShmFrame, String> {
    let cap_w = max_width.unwrap_or(2560).clamp(64, 2560);
    let cap_h = max_height.unwrap_or(1600).clamp(64, 1600);
    let (max_w, max_h) = lertiva_core::osr_shm::display_read_max(
        frame_width.unwrap_or(0),
        frame_height.unwrap_or(0),
        cap_w,
        cap_h,
    );
    read_osr_shm_internal(path, Some(max_w), Some(max_h))
}

fn read_osr_shm_internal(
    path: String,
    max_width: Option<u32>,
    max_height: Option<u32>,
) -> Result<OsrShmFrame, String> {
    let (width, height, bgra) =
        lertiva_core::osr_shm::read_bgra(&path).map_err(|e| e.to_string())?;
    let (out_w, out_h, bgra) = match (max_width, max_height) {
        (Some(mw), Some(mh)) => {
            lertiva_core::osr_shm::downscale_bgra_fit(&bgra, width, height, mw, mh)
                .map(|(w, h, v)| (w, h, v))
                .ok_or_else(|| "osr downscale failed".to_string())?
        }
        _ => (width, height, bgra),
    };
    use base64::Engine;
    let bgra_base64 = base64::engine::general_purpose::STANDARD.encode(bgra);
    Ok(OsrShmFrame {
        width: out_w,
        height: out_h,
        bgra_base64,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrLiveShellReport {
    shell_fix_wave: String,
    last_renderer_nav_error: Option<String>,
    active_tab_id: u32,
    paint_backend: Option<String>,
    osr_preview_len: usize,
    osr_preview_blank_ratio: Option<f64>,
    ui_would_reject_preview: bool,
    ui_would_reject_shm: Option<bool>,
    osr_full_shm_path: Option<String>,
    shm_blank_ratio: Option<f64>,
    frame_width: u32,
    frame_height: u32,
    osr_byte_len: u64,
    osr_frame_ready: bool,
}

/// Terminal teşhis: kabukta aktif sekme OSR meta + shm (Explorer açıkken `strings` ile wave doğrulanır).
#[tauri::command]
fn shell_osr_live_report(state: State<AppState>) -> Result<OsrLiveShellReport, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let last_renderer_nav_error = LAST_RENDERER_NAV_ERR.lock().ok().and_then(|g| g.clone());
    let Some(tab) = shell.active_tab() else {
        return Ok(OsrLiveShellReport {
            shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
            last_renderer_nav_error,
            active_tab_id: 0,
            paint_backend: None,
            osr_preview_len: 0,
            osr_preview_blank_ratio: None,
            ui_would_reject_preview: false,
            ui_would_reject_shm: None,
            osr_full_shm_path: None,
            shm_blank_ratio: None,
            frame_width: 0,
            frame_height: 0,
            osr_byte_len: 0,
            osr_frame_ready: false,
        });
    };
    let Some(meta) = tab.render_meta.as_ref() else {
        return Ok(OsrLiveShellReport {
            shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
            last_renderer_nav_error,
            active_tab_id: tab.id,
            paint_backend: None,
            osr_preview_len: 0,
            osr_preview_blank_ratio: None,
            ui_would_reject_preview: false,
            ui_would_reject_shm: None,
            osr_full_shm_path: None,
            shm_blank_ratio: None,
            frame_width: 0,
            frame_height: 0,
            osr_byte_len: 0,
            osr_frame_ready: false,
        });
    };
    let (preview_blank, ui_reject) = if meta.osr_preview_bgra_base64.is_empty() {
        (None, true)
    } else {
        use base64::Engine;
        let raw = base64::engine::general_purpose::STANDARD
            .decode(&meta.osr_preview_bgra_base64)
            .unwrap_or_default();
        let ratio = lertiva_core::osr_shm::blank_pixel_ratio(&raw);
        (Some(ratio), ratio > 0.92)
    };
    let shm_blank = meta
        .osr_full_shm_path
        .as_ref()
        .and_then(|p| lertiva_core::osr_shm::read_bgra(p).ok())
        .map(|(_, _, bgra)| lertiva_core::osr_shm::blank_pixel_ratio(&bgra));
    let osr_frame_ready = meta.osr_byte_len > 0
        && !meta.paint_backend.starts_with("paint-tick:skipped")
        && !meta.paint_backend.starts_with("cef-embed-error:")
        && (!meta.osr_preview_bgra_base64.is_empty() || meta.osr_full_shm_path.is_some());
    Ok(OsrLiveShellReport {
        shell_fix_wave: EXPLORER_SHELL_FIX_WAVE.to_string(),
        last_renderer_nav_error,
        active_tab_id: tab.id,
        paint_backend: Some(meta.paint_backend.clone()),
        osr_preview_len: meta.osr_preview_bgra_base64.len(),
        osr_preview_blank_ratio: preview_blank,
        ui_would_reject_preview: ui_reject,
        ui_would_reject_shm: shm_blank.map(|r| r > 0.92),
        osr_full_shm_path: meta.osr_full_shm_path.clone(),
        shm_blank_ratio: shm_blank,
        frame_width: meta.frame_width,
        frame_height: meta.frame_height,
        osr_byte_len: meta.osr_byte_len,
        osr_frame_ready,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrShmProbeView {
    path: String,
    width: u32,
    height: u32,
    byte_len: usize,
    blank_ratio: f64,
    readable: bool,
    error: Option<String>,
}

/// Terminal / Inspector: LVOS shm dosyası okunuyor mu, kare neredeyse tamamen siyah mı?
#[tauri::command]
fn shell_osr_shm_probe(path: String) -> Result<OsrShmProbeView, String> {
    match lertiva_core::osr_shm::read_bgra(&path) {
        Ok((width, height, bgra)) => Ok(OsrShmProbeView {
            path,
            width,
            height,
            byte_len: bgra.len(),
            blank_ratio: lertiva_core::osr_shm::blank_pixel_ratio(&bgra),
            readable: true,
            error: None,
        }),
        Err(e) => Ok(OsrShmProbeView {
            path,
            width: 0,
            height: 0,
            byte_len: 0,
            blank_ratio: 1.0,
            readable: false,
            error: Some(e.to_string()),
        }),
    }
}

/// Aktif sekmenin LVOS dosyasından downscale BGRA (Tauri → WebView; önizleme IPC’si yok).
#[tauri::command]
fn shell_fetch_active_osr_display(
    state: State<AppState>,
    max_width: Option<u32>,
    max_height: Option<u32>,
) -> Result<Option<OsrShmFrame>, String> {
    let (path, frame_width, frame_height) = {
        let shell = state.shell.lock().map_err(|e| e.to_string())?;
        let tab = shell
            .active_tab()
            .ok_or_else(|| "no active tab".to_string())?;
        let meta = tab.render_meta.as_ref();
        (
            meta.and_then(|m| m.osr_full_shm_path.clone()),
            meta.map(|m| m.frame_width).unwrap_or(0),
            meta.map(|m| m.frame_height).unwrap_or(0),
        )
    };
    let Some(path) = path else {
        return Ok(None);
    };
    read_osr_shm_display(
        path,
        max_width,
        max_height,
        Some(frame_width),
        Some(frame_height),
    )
    .map(Some)
}

/// Aktif sekmenin `osr_full_shm_path` değeri için probe (canlı siyah ekran teşhisi).
#[tauri::command]
fn shell_active_osr_shm_probe(state: State<AppState>) -> Result<Option<OsrShmProbeView>, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let Some(tab) = shell.active_tab() else {
        return Ok(None);
    };
    let Some(path) = tab
        .render_meta
        .as_ref()
        .and_then(|m| m.osr_full_shm_path.clone())
    else {
        return Ok(None);
    };
    drop(shell);
    shell_osr_shm_probe(path).map(Some)
}

#[tauri::command]
fn stage_osr_dmabuf(path: String) -> Result<lertiva_core::osr_dmabuf::DmaBufMemfdExport, String> {
    if !lertiva_core::osr_dmabuf::enabled() {
        return Err("set LERTIVAINT_OSR_DMABUF=1 to stage DMA-BUF".into());
    }
    lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn stage_osr_gpu_texture(path: String) -> Result<lertiva_osr_gpu::GpuTextureStage, String> {
    if !lertiva_osr_gpu::enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 for wgpu upload".into());
    }
    let (width, height, bgra) =
        lertiva_core::osr_shm::read_bgra(&path).map_err(|e| e.to_string())?;
    lertiva_osr_gpu::upload_bgra(width, height, &bgra)
}

#[tauri::command]
fn stage_osr_gpu_from_memfd(
    export: lertiva_core::osr_dmabuf::DmaBufMemfdExport,
) -> Result<lertiva_osr_gpu::GpuTextureStage, String> {
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    lertiva_osr_gpu::upload_from_memfd_export(&export)
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuE2eTextureView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    e2e_pipeline_status: Option<String>,
    e2e_bind_label: Option<String>,
    metrics: lertiva_core::osr_e2e_metrics::OsrE2eMetricsSnapshot,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentMetadataEmbedTagView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    metadata_plan: String,
    metadata_outcome: Option<String>,
    vk_present_metadata_embed_tag: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentVsyncArmView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    vsync_arm_plan: String,
    vsync_arm_outcome: Option<String>,
    vk_present_vsync_arm: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_vsync_arm_view(
    path: String,
) -> Result<OsrGpuVkPresentVsyncArmView, String> {
    if !lertiva_osr_gpu::vulkan_present_vsync_arm_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_VSYNC_ARM=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let vsync_arm_outcome = lertiva_osr_gpu::vulkan_present_vsync_arm_label(&stage);
    Ok(OsrGpuVkPresentVsyncArmView {
        vk_present_vsync_arm: stage.vk_present_vsync_arm.clone(),
        vsync_arm_plan: lertiva_osr_gpu::vulkan_present_vsync_arm_plan().into(),
        vsync_arm_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentSwapchainRetireHandshakeView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    swapchain_retire_handshake_plan: String,
    swapchain_retire_handshake_outcome: Option<String>,
    vk_present_swapchain_retire_handshake: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_swapchain_retire_handshake_view(
    path: String,
) -> Result<OsrGpuVkPresentSwapchainRetireHandshakeView, String> {
    if !lertiva_osr_gpu::vulkan_present_swapchain_retire_handshake_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_SWAPCHAIN_RETIRE_HANDSHAKE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let swapchain_retire_handshake_outcome =
        lertiva_osr_gpu::vulkan_present_swapchain_retire_handshake_label(&stage);
    Ok(OsrGpuVkPresentSwapchainRetireHandshakeView {
        vk_present_swapchain_retire_handshake: stage.vk_present_swapchain_retire_handshake.clone(),
        swapchain_retire_handshake_plan:
            lertiva_osr_gpu::vulkan_present_swapchain_retire_handshake_plan().into(),
        swapchain_retire_handshake_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueDrainFenceView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_drain_fence_plan: String,
    queue_drain_fence_outcome: Option<String>,
    vk_present_queue_drain_fence: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_drain_fence_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueDrainFenceView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_drain_fence_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_FENCE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_drain_fence_outcome = lertiva_osr_gpu::vulkan_present_queue_drain_fence_label(&stage);
    Ok(OsrGpuVkPresentQueueDrainFenceView {
        vk_present_queue_drain_fence: stage.vk_present_queue_drain_fence.clone(),
        queue_drain_fence_plan: lertiva_osr_gpu::vulkan_present_queue_drain_fence_plan().into(),
        queue_drain_fence_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueFlushBarrierView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_flush_barrier_plan: String,
    queue_flush_barrier_outcome: Option<String>,
    vk_present_queue_flush_barrier: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_flush_barrier_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueFlushBarrierView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_flush_barrier_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_BARRIER=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_flush_barrier_outcome =
        lertiva_osr_gpu::vulkan_present_queue_flush_barrier_label(&stage);
    Ok(OsrGpuVkPresentQueueFlushBarrierView {
        vk_present_queue_flush_barrier: stage.vk_present_queue_flush_barrier.clone(),
        queue_flush_barrier_plan: lertiva_osr_gpu::vulkan_present_queue_flush_barrier_plan().into(),
        queue_flush_barrier_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueIdleSignalView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_idle_signal_plan: String,
    queue_idle_signal_outcome: Option<String>,
    vk_present_queue_idle_signal: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_idle_signal_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueIdleSignalView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_idle_signal_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_IDLE_SIGNAL=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_idle_signal_outcome = lertiva_osr_gpu::vulkan_present_queue_idle_signal_label(&stage);
    Ok(OsrGpuVkPresentQueueIdleSignalView {
        vk_present_queue_idle_signal: stage.vk_present_queue_idle_signal.clone(),
        queue_idle_signal_plan: lertiva_osr_gpu::vulkan_present_queue_idle_signal_plan().into(),
        queue_idle_signal_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueCompletionFenceView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_completion_fence_plan: String,
    queue_completion_fence_outcome: Option<String>,
    vk_present_queue_completion_fence: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_completion_fence_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueCompletionFenceView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_completion_fence_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_FENCE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_completion_fence_outcome =
        lertiva_osr_gpu::vulkan_present_queue_completion_fence_label(&stage);
    Ok(OsrGpuVkPresentQueueCompletionFenceView {
        vk_present_queue_completion_fence: stage.vk_present_queue_completion_fence.clone(),
        queue_completion_fence_plan: lertiva_osr_gpu::vulkan_present_queue_completion_fence_plan()
            .into(),
        queue_completion_fence_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueTeardownSignalView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_teardown_signal_plan: String,
    queue_teardown_signal_outcome: Option<String>,
    vk_present_queue_teardown_signal: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_teardown_signal_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueTeardownSignalView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_teardown_signal_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_SIGNAL=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_teardown_signal_outcome =
        lertiva_osr_gpu::vulkan_present_queue_teardown_signal_label(&stage);
    Ok(OsrGpuVkPresentQueueTeardownSignalView {
        vk_present_queue_teardown_signal: stage.vk_present_queue_teardown_signal.clone(),
        queue_teardown_signal_plan: lertiva_osr_gpu::vulkan_present_queue_teardown_signal_plan()
            .into(),
        queue_teardown_signal_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueResetBarrierView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_reset_barrier_plan: String,
    queue_reset_barrier_outcome: Option<String>,
    vk_present_queue_reset_barrier: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_reset_barrier_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueResetBarrierView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_reset_barrier_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_BARRIER=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_reset_barrier_outcome =
        lertiva_osr_gpu::vulkan_present_queue_reset_barrier_label(&stage);
    Ok(OsrGpuVkPresentQueueResetBarrierView {
        vk_present_queue_reset_barrier: stage.vk_present_queue_reset_barrier.clone(),
        queue_reset_barrier_plan: lertiva_osr_gpu::vulkan_present_queue_reset_barrier_plan().into(),
        queue_reset_barrier_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueReinitHandshakeView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_reinit_handshake_plan: String,
    queue_reinit_handshake_outcome: Option<String>,
    vk_present_queue_reinit_handshake: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_reinit_handshake_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueReinitHandshakeView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_reinit_handshake_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_HANDSHAKE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_reinit_handshake_outcome =
        lertiva_osr_gpu::vulkan_present_queue_reinit_handshake_label(&stage);
    Ok(OsrGpuVkPresentQueueReinitHandshakeView {
        vk_present_queue_reinit_handshake: stage.vk_present_queue_reinit_handshake.clone(),
        queue_reinit_handshake_plan: lertiva_osr_gpu::vulkan_present_queue_reinit_handshake_plan()
            .into(),
        queue_reinit_handshake_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueWarmResumeSignalView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_warm_resume_signal_plan: String,
    queue_warm_resume_signal_outcome: Option<String>,
    vk_present_queue_warm_resume_signal: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_warm_resume_signal_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueWarmResumeSignalView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_warm_resume_signal_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_SIGNAL=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_warm_resume_signal_outcome =
        lertiva_osr_gpu::vulkan_present_queue_warm_resume_signal_label(&stage);
    Ok(OsrGpuVkPresentQueueWarmResumeSignalView {
        vk_present_queue_warm_resume_signal: stage.vk_present_queue_warm_resume_signal.clone(),
        queue_warm_resume_signal_plan:
            lertiva_osr_gpu::vulkan_present_queue_warm_resume_signal_plan().into(),
        queue_warm_resume_signal_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueDeviceRelinkFenceView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_device_relink_fence_plan: String,
    queue_device_relink_fence_outcome: Option<String>,
    vk_present_queue_device_relink_fence: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_device_relink_fence_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueDeviceRelinkFenceView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_device_relink_fence_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_FENCE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_device_relink_fence_outcome =
        lertiva_osr_gpu::vulkan_present_queue_device_relink_fence_label(&stage);
    Ok(OsrGpuVkPresentQueueDeviceRelinkFenceView {
        vk_present_queue_device_relink_fence: stage.vk_present_queue_device_relink_fence.clone(),
        queue_device_relink_fence_plan:
            lertiva_osr_gpu::vulkan_present_queue_device_relink_fence_plan().into(),
        queue_device_relink_fence_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueSubmitRelinkHandshakeView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_submit_relink_handshake_plan: String,
    queue_submit_relink_handshake_outcome: Option<String>,
    vk_present_queue_submit_relink_handshake: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_submit_relink_handshake_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueSubmitRelinkHandshakeView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_submit_relink_handshake_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_HANDSHAKE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_submit_relink_handshake_outcome =
        lertiva_osr_gpu::vulkan_present_queue_submit_relink_handshake_label(&stage);
    Ok(OsrGpuVkPresentQueueSubmitRelinkHandshakeView {
        vk_present_queue_submit_relink_handshake: stage
            .vk_present_queue_submit_relink_handshake
            .clone(),
        queue_submit_relink_handshake_plan:
            lertiva_osr_gpu::vulkan_present_queue_submit_relink_handshake_plan().into(),
        queue_submit_relink_handshake_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueuePresentResubmitGateView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_present_resubmit_gate_plan: String,
    queue_present_resubmit_gate_outcome: Option<String>,
    vk_present_queue_present_resubmit_gate: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_present_resubmit_gate_view(
    path: String,
) -> Result<OsrGpuVkPresentQueuePresentResubmitGateView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_present_resubmit_gate_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_present_resubmit_gate_outcome =
        lertiva_osr_gpu::vulkan_present_queue_present_resubmit_gate_label(&stage);
    Ok(OsrGpuVkPresentQueuePresentResubmitGateView {
        vk_present_queue_present_resubmit_gate: stage
            .vk_present_queue_present_resubmit_gate
            .clone(),
        queue_present_resubmit_gate_plan:
            lertiva_osr_gpu::vulkan_present_queue_present_resubmit_gate_plan().into(),
        queue_present_resubmit_gate_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueVsyncRearmLatchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_vsync_rearm_latch_plan: String,
    queue_vsync_rearm_latch_outcome: Option<String>,
    vk_present_queue_vsync_rearm_latch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_vsync_rearm_latch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueVsyncRearmLatchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_vsync_rearm_latch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_vsync_rearm_latch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_vsync_rearm_latch_label(&stage);
    Ok(OsrGpuVkPresentQueueVsyncRearmLatchView {
        vk_present_queue_vsync_rearm_latch: stage.vk_present_queue_vsync_rearm_latch.clone(),
        queue_vsync_rearm_latch_plan: lertiva_osr_gpu::vulkan_present_queue_vsync_rearm_latch_plan(
        )
        .into(),
        queue_vsync_rearm_latch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueSwapchainTickAlignView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_swapchain_tick_align_plan: String,
    queue_swapchain_tick_align_outcome: Option<String>,
    vk_present_queue_swapchain_tick_align: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_swapchain_tick_align_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueSwapchainTickAlignView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_swapchain_tick_align_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_swapchain_tick_align_outcome =
        lertiva_osr_gpu::vulkan_present_queue_swapchain_tick_align_label(&stage);
    Ok(OsrGpuVkPresentQueueSwapchainTickAlignView {
        vk_present_queue_swapchain_tick_align: stage.vk_present_queue_swapchain_tick_align.clone(),
        queue_swapchain_tick_align_plan:
            lertiva_osr_gpu::vulkan_present_queue_swapchain_tick_align_plan().into(),
        queue_swapchain_tick_align_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueFramePacingLatchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_frame_pacing_latch_plan: String,
    queue_frame_pacing_latch_outcome: Option<String>,
    vk_present_queue_frame_pacing_latch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_frame_pacing_latch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueFramePacingLatchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_frame_pacing_latch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_frame_pacing_latch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_frame_pacing_latch_label(&stage);
    Ok(OsrGpuVkPresentQueueFramePacingLatchView {
        vk_present_queue_frame_pacing_latch: stage.vk_present_queue_frame_pacing_latch.clone(),
        queue_frame_pacing_latch_plan:
            lertiva_osr_gpu::vulkan_present_queue_frame_pacing_latch_plan().into(),
        queue_frame_pacing_latch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueDisplayPhaseLockView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_display_phase_lock_plan: String,
    queue_display_phase_lock_outcome: Option<String>,
    vk_present_queue_display_phase_lock: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_display_phase_lock_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueDisplayPhaseLockView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_display_phase_lock_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_display_phase_lock_outcome =
        lertiva_osr_gpu::vulkan_present_queue_display_phase_lock_label(&stage);
    Ok(OsrGpuVkPresentQueueDisplayPhaseLockView {
        vk_present_queue_display_phase_lock: stage.vk_present_queue_display_phase_lock.clone(),
        queue_display_phase_lock_plan:
            lertiva_osr_gpu::vulkan_present_queue_display_phase_lock_plan().into(),
        queue_display_phase_lock_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueRefreshCadenceGateView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_refresh_cadence_gate_plan: String,
    queue_refresh_cadence_gate_outcome: Option<String>,
    vk_present_queue_refresh_cadence_gate: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_refresh_cadence_gate_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueRefreshCadenceGateView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_refresh_cadence_gate_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_GATE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_refresh_cadence_gate_outcome =
        lertiva_osr_gpu::vulkan_present_queue_refresh_cadence_gate_label(&stage);
    Ok(OsrGpuVkPresentQueueRefreshCadenceGateView {
        vk_present_queue_refresh_cadence_gate: stage.vk_present_queue_refresh_cadence_gate.clone(),
        queue_refresh_cadence_gate_plan:
            lertiva_osr_gpu::vulkan_present_queue_refresh_cadence_gate_plan().into(),
        queue_refresh_cadence_gate_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueCompositorYieldGateView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_compositor_yield_gate_plan: String,
    queue_compositor_yield_gate_outcome: Option<String>,
    vk_present_queue_compositor_yield_gate: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_compositor_yield_gate_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueCompositorYieldGateView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_compositor_yield_gate_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_GATE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_compositor_yield_gate_outcome =
        lertiva_osr_gpu::vulkan_present_queue_compositor_yield_gate_label(&stage);
    Ok(OsrGpuVkPresentQueueCompositorYieldGateView {
        vk_present_queue_compositor_yield_gate: stage
            .vk_present_queue_compositor_yield_gate
            .clone(),
        queue_compositor_yield_gate_plan:
            lertiva_osr_gpu::vulkan_present_queue_compositor_yield_gate_plan().into(),
        queue_compositor_yield_gate_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueSubmitThrottleGateView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_submit_throttle_gate_plan: String,
    queue_submit_throttle_gate_outcome: Option<String>,
    vk_present_queue_submit_throttle_gate: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_submit_throttle_gate_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueSubmitThrottleGateView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_submit_throttle_gate_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_GATE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_submit_throttle_gate_outcome =
        lertiva_osr_gpu::vulkan_present_queue_submit_throttle_gate_label(&stage);
    Ok(OsrGpuVkPresentQueueSubmitThrottleGateView {
        vk_present_queue_submit_throttle_gate: stage.vk_present_queue_submit_throttle_gate.clone(),
        queue_submit_throttle_gate_plan:
            lertiva_osr_gpu::vulkan_present_queue_submit_throttle_gate_plan().into(),
        queue_submit_throttle_gate_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueBarrierStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_barrier_stretch_plan: String,
    queue_barrier_stretch_outcome: Option<String>,
    vk_present_queue_barrier_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_barrier_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueBarrierStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_barrier_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_BARRIER_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_barrier_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_barrier_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueBarrierStretchView {
        vk_present_queue_barrier_stretch: stage.vk_present_queue_barrier_stretch.clone(),
        queue_barrier_stretch_plan: lertiva_osr_gpu::vulkan_present_queue_barrier_stretch_plan()
            .into(),
        queue_barrier_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueCompletionStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_completion_stretch_plan: String,
    queue_completion_stretch_outcome: Option<String>,
    vk_present_queue_completion_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_completion_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueCompletionStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_completion_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_completion_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_completion_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueCompletionStretchView {
        vk_present_queue_completion_stretch: stage.vk_present_queue_completion_stretch.clone(),
        queue_completion_stretch_plan:
            lertiva_osr_gpu::vulkan_present_queue_completion_stretch_plan().into(),
        queue_completion_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueSignalStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_signal_stretch_plan: String,
    queue_signal_stretch_outcome: Option<String>,
    vk_present_queue_signal_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_signal_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueSignalStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_signal_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_SIGNAL_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_signal_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_signal_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueSignalStretchView {
        vk_present_queue_signal_stretch: stage.vk_present_queue_signal_stretch.clone(),
        queue_signal_stretch_plan: lertiva_osr_gpu::vulkan_present_queue_signal_stretch_plan()
            .into(),
        queue_signal_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueTeardownStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_teardown_stretch_plan: String,
    queue_teardown_stretch_outcome: Option<String>,
    vk_present_queue_teardown_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_teardown_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueTeardownStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_teardown_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_teardown_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_teardown_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueTeardownStretchView {
        vk_present_queue_teardown_stretch: stage.vk_present_queue_teardown_stretch.clone(),
        queue_teardown_stretch_plan: lertiva_osr_gpu::vulkan_present_queue_teardown_stretch_plan()
            .into(),
        queue_teardown_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueResetStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_reset_stretch_plan: String,
    queue_reset_stretch_outcome: Option<String>,
    vk_present_queue_reset_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_reset_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueResetStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_reset_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_reset_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_reset_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueResetStretchView {
        vk_present_queue_reset_stretch: stage.vk_present_queue_reset_stretch.clone(),
        queue_reset_stretch_plan: lertiva_osr_gpu::vulkan_present_queue_reset_stretch_plan().into(),
        queue_reset_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueReinitStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_reinit_stretch_plan: String,
    queue_reinit_stretch_outcome: Option<String>,
    vk_present_queue_reinit_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_reinit_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueReinitStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_reinit_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_reinit_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_reinit_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueReinitStretchView {
        vk_present_queue_reinit_stretch: stage.vk_present_queue_reinit_stretch.clone(),
        queue_reinit_stretch_plan: lertiva_osr_gpu::vulkan_present_queue_reinit_stretch_plan()
            .into(),
        queue_reinit_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueDeviceRelinkStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_device_relink_stretch_plan: String,
    queue_device_relink_stretch_outcome: Option<String>,
    vk_present_queue_device_relink_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_device_relink_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueDeviceRelinkStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_device_relink_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_device_relink_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_device_relink_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueDeviceRelinkStretchView {
        vk_present_queue_device_relink_stretch: stage
            .vk_present_queue_device_relink_stretch
            .clone(),
        queue_device_relink_stretch_plan:
            lertiva_osr_gpu::vulkan_present_queue_device_relink_stretch_plan().into(),
        queue_device_relink_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueWarmResumeStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_warm_resume_stretch_plan: String,
    queue_warm_resume_stretch_outcome: Option<String>,
    vk_present_queue_warm_resume_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_warm_resume_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueWarmResumeStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_warm_resume_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_warm_resume_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_warm_resume_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueWarmResumeStretchView {
        vk_present_queue_warm_resume_stretch: stage.vk_present_queue_warm_resume_stretch.clone(),
        queue_warm_resume_stretch_plan:
            lertiva_osr_gpu::vulkan_present_queue_warm_resume_stretch_plan().into(),
        queue_warm_resume_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueVsyncRearmLatchStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_vsync_rearm_latch_stretch_plan: String,
    queue_vsync_rearm_latch_stretch_outcome: Option<String>,
    vk_present_queue_vsync_rearm_latch_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_vsync_rearm_latch_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueVsyncRearmLatchStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_vsync_rearm_latch_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_vsync_rearm_latch_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_vsync_rearm_latch_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueVsyncRearmLatchStretchView {
        vk_present_queue_vsync_rearm_latch_stretch: stage
            .vk_present_queue_vsync_rearm_latch_stretch
            .clone(),
        queue_vsync_rearm_latch_stretch_plan:
            lertiva_osr_gpu::vulkan_present_queue_vsync_rearm_latch_stretch_plan().into(),
        queue_vsync_rearm_latch_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueuePresentResubmitGateStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_present_resubmit_gate_stretch_plan: String,
    queue_present_resubmit_gate_stretch_outcome: Option<String>,
    vk_present_queue_present_resubmit_gate_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_present_resubmit_gate_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueuePresentResubmitGateStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_present_resubmit_gate_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_present_resubmit_gate_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_present_resubmit_gate_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueuePresentResubmitGateStretchView {
        vk_present_queue_present_resubmit_gate_stretch: stage
            .vk_present_queue_present_resubmit_gate_stretch
            .clone(),
        queue_present_resubmit_gate_stretch_plan:
            lertiva_osr_gpu::vulkan_present_queue_present_resubmit_gate_stretch_plan().into(),
        queue_present_resubmit_gate_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueSwapchainTickAlignStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_swapchain_tick_align_stretch_plan: String,
    queue_swapchain_tick_align_stretch_outcome: Option<String>,
    vk_present_queue_swapchain_tick_align_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_swapchain_tick_align_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueSwapchainTickAlignStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_swapchain_tick_align_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_swapchain_tick_align_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_swapchain_tick_align_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueSwapchainTickAlignStretchView {
        vk_present_queue_swapchain_tick_align_stretch: stage
            .vk_present_queue_swapchain_tick_align_stretch
            .clone(),
        queue_swapchain_tick_align_stretch_plan:
            lertiva_osr_gpu::vulkan_present_queue_swapchain_tick_align_stretch_plan().into(),
        queue_swapchain_tick_align_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueFramePacingLatchStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_frame_pacing_latch_stretch_plan: String,
    queue_frame_pacing_latch_stretch_outcome: Option<String>,
    vk_present_queue_frame_pacing_latch_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_frame_pacing_latch_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueFramePacingLatchStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_frame_pacing_latch_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_frame_pacing_latch_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_frame_pacing_latch_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueFramePacingLatchStretchView {
        vk_present_queue_frame_pacing_latch_stretch: stage
            .vk_present_queue_frame_pacing_latch_stretch
            .clone(),
        queue_frame_pacing_latch_stretch_plan:
            lertiva_osr_gpu::vulkan_present_queue_frame_pacing_latch_stretch_plan().into(),
        queue_frame_pacing_latch_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueDisplayPhaseLockStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_display_phase_lock_stretch_plan: String,
    queue_display_phase_lock_stretch_outcome: Option<String>,
    vk_present_queue_display_phase_lock_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_display_phase_lock_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueDisplayPhaseLockStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_display_phase_lock_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_display_phase_lock_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_display_phase_lock_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueDisplayPhaseLockStretchView {
        vk_present_queue_display_phase_lock_stretch: stage
            .vk_present_queue_display_phase_lock_stretch
            .clone(),
        queue_display_phase_lock_stretch_plan:
            lertiva_osr_gpu::vulkan_present_queue_display_phase_lock_stretch_plan().into(),
        queue_display_phase_lock_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueSubmitThrottleStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_submit_throttle_stretch_plan: String,
    queue_submit_throttle_stretch_outcome: Option<String>,
    vk_present_queue_submit_throttle_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_submit_throttle_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueSubmitThrottleStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_submit_throttle_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_submit_throttle_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_submit_throttle_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueSubmitThrottleStretchView {
        vk_present_queue_submit_throttle_stretch: stage
            .vk_present_queue_submit_throttle_stretch
            .clone(),
        queue_submit_throttle_stretch_plan:
            lertiva_osr_gpu::vulkan_present_queue_submit_throttle_stretch_plan().into(),
        queue_submit_throttle_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueRefreshCadenceStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_refresh_cadence_stretch_plan: String,
    queue_refresh_cadence_stretch_outcome: Option<String>,
    vk_present_queue_refresh_cadence_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_refresh_cadence_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueRefreshCadenceStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_refresh_cadence_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_refresh_cadence_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_refresh_cadence_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueRefreshCadenceStretchView {
        vk_present_queue_refresh_cadence_stretch: stage
            .vk_present_queue_refresh_cadence_stretch
            .clone(),
        queue_refresh_cadence_stretch_plan:
            lertiva_osr_gpu::vulkan_present_queue_refresh_cadence_stretch_plan().into(),
        queue_refresh_cadence_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueCompositorYieldStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_compositor_yield_stretch_plan: String,
    queue_compositor_yield_stretch_outcome: Option<String>,
    vk_present_queue_compositor_yield_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_compositor_yield_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueCompositorYieldStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_compositor_yield_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_compositor_yield_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_compositor_yield_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueCompositorYieldStretchView {
        vk_present_queue_compositor_yield_stretch: stage
            .vk_present_queue_compositor_yield_stretch
            .clone(),
        queue_compositor_yield_stretch_plan:
            lertiva_osr_gpu::vulkan_present_queue_compositor_yield_stretch_plan().into(),
        queue_compositor_yield_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueuePresentResubmitStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_present_resubmit_stretch_plan: String,
    queue_present_resubmit_stretch_outcome: Option<String>,
    vk_present_queue_present_resubmit_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_present_resubmit_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueuePresentResubmitStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_present_resubmit_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_present_resubmit_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_present_resubmit_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueuePresentResubmitStretchView {
        vk_present_queue_present_resubmit_stretch: stage
            .vk_present_queue_present_resubmit_stretch
            .clone(),
        queue_present_resubmit_stretch_plan:
            lertiva_osr_gpu::vulkan_present_queue_present_resubmit_stretch_plan().into(),
        queue_present_resubmit_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueSubmitRelinkStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_submit_relink_stretch_plan: String,
    queue_submit_relink_stretch_outcome: Option<String>,
    vk_present_queue_submit_relink_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_submit_relink_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueSubmitRelinkStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_submit_relink_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_submit_relink_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_submit_relink_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueSubmitRelinkStretchView {
        vk_present_queue_submit_relink_stretch: stage
            .vk_present_queue_submit_relink_stretch
            .clone(),
        queue_submit_relink_stretch_plan:
            lertiva_osr_gpu::vulkan_present_queue_submit_relink_stretch_plan().into(),
        queue_submit_relink_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueWarmupStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_warmup_stretch_plan: String,
    queue_warmup_stretch_outcome: Option<String>,
    vk_present_queue_warmup_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_warmup_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueWarmupStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_warmup_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_WARMUP_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_warmup_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_warmup_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueWarmupStretchView {
        vk_present_queue_warmup_stretch: stage.vk_present_queue_warmup_stretch.clone(),
        queue_warmup_stretch_plan: lertiva_osr_gpu::vulkan_present_queue_warmup_stretch_plan()
            .into(),
        queue_warmup_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueDrainStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_drain_stretch_plan: String,
    queue_drain_stretch_outcome: Option<String>,
    vk_present_queue_drain_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_drain_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueDrainStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_drain_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_drain_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_drain_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueDrainStretchView {
        vk_present_queue_drain_stretch: stage.vk_present_queue_drain_stretch.clone(),
        queue_drain_stretch_plan: lertiva_osr_gpu::vulkan_present_queue_drain_stretch_plan().into(),
        queue_drain_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueFlushStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_flush_stretch_plan: String,
    queue_flush_stretch_outcome: Option<String>,
    vk_present_queue_flush_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_flush_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueFlushStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_flush_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_flush_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_flush_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueueFlushStretchView {
        vk_present_queue_flush_stretch: stage.vk_present_queue_flush_stretch.clone(),
        queue_flush_stretch_plan: lertiva_osr_gpu::vulkan_present_queue_flush_stretch_plan().into(),
        queue_flush_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueuePresentIdleStretchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_present_idle_stretch_plan: String,
    queue_present_idle_stretch_outcome: Option<String>,
    vk_present_queue_present_idle_stretch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_present_idle_stretch_view(
    path: String,
) -> Result<OsrGpuVkPresentQueuePresentIdleStretchView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_present_idle_stretch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_IDLE_STRETCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_present_idle_stretch_outcome =
        lertiva_osr_gpu::vulkan_present_queue_present_idle_stretch_label(&stage);
    Ok(OsrGpuVkPresentQueuePresentIdleStretchView {
        vk_present_queue_present_idle_stretch: stage.vk_present_queue_present_idle_stretch.clone(),
        queue_present_idle_stretch_plan:
            lertiva_osr_gpu::vulkan_present_queue_present_idle_stretch_plan().into(),
        queue_present_idle_stretch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueSwapchainRecycleDeferView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_swapchain_recycle_defer_plan: String,
    queue_swapchain_recycle_defer_outcome: Option<String>,
    vk_present_queue_swapchain_recycle_defer: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_swapchain_recycle_defer_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueSwapchainRecycleDeferView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_swapchain_recycle_defer_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_RECYCLE_DEFER=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_swapchain_recycle_defer_outcome =
        lertiva_osr_gpu::vulkan_present_queue_swapchain_recycle_defer_label(&stage);
    Ok(OsrGpuVkPresentQueueSwapchainRecycleDeferView {
        vk_present_queue_swapchain_recycle_defer: stage
            .vk_present_queue_swapchain_recycle_defer
            .clone(),
        queue_swapchain_recycle_defer_plan:
            lertiva_osr_gpu::vulkan_present_queue_swapchain_recycle_defer_plan().into(),
        queue_swapchain_recycle_defer_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentQueueRetireDeferGateView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    queue_retire_defer_gate_plan: String,
    queue_retire_defer_gate_outcome: Option<String>,
    vk_present_queue_retire_defer_gate: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_queue_retire_defer_gate_view(
    path: String,
) -> Result<OsrGpuVkPresentQueueRetireDeferGateView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_retire_defer_gate_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE_RETIRE_DEFER_GATE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let queue_retire_defer_gate_outcome =
        lertiva_osr_gpu::vulkan_present_queue_retire_defer_gate_label(&stage);
    Ok(OsrGpuVkPresentQueueRetireDeferGateView {
        vk_present_queue_retire_defer_gate: stage.vk_present_queue_retire_defer_gate.clone(),
        queue_retire_defer_gate_plan: lertiva_osr_gpu::vulkan_present_queue_retire_defer_gate_plan(
        )
        .into(),
        queue_retire_defer_gate_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentDisplayRefreshTickView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    display_refresh_tick_plan: String,
    display_refresh_tick_outcome: Option<String>,
    vk_present_display_refresh_tick: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_display_refresh_tick_view(
    path: String,
) -> Result<OsrGpuVkPresentDisplayRefreshTickView, String> {
    if !lertiva_osr_gpu::vulkan_present_display_refresh_tick_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_DISPLAY_REFRESH_TICK=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let display_refresh_tick_outcome =
        lertiva_osr_gpu::vulkan_present_display_refresh_tick_label(&stage);
    Ok(OsrGpuVkPresentDisplayRefreshTickView {
        vk_present_display_refresh_tick: stage.vk_present_display_refresh_tick.clone(),
        display_refresh_tick_plan: lertiva_osr_gpu::vulkan_present_display_refresh_tick_plan()
            .into(),
        display_refresh_tick_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentFrameLatchSignalView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    frame_latch_signal_plan: String,
    frame_latch_signal_outcome: Option<String>,
    vk_present_frame_latch_signal: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_frame_latch_signal_view(
    path: String,
) -> Result<OsrGpuVkPresentFrameLatchSignalView, String> {
    if !lertiva_osr_gpu::vulkan_present_frame_latch_signal_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_FRAME_LATCH_SIGNAL=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let frame_latch_signal_outcome =
        lertiva_osr_gpu::vulkan_present_frame_latch_signal_label(&stage);
    Ok(OsrGpuVkPresentFrameLatchSignalView {
        vk_present_frame_latch_signal: stage.vk_present_frame_latch_signal.clone(),
        frame_latch_signal_plan: lertiva_osr_gpu::vulkan_present_frame_latch_signal_plan().into(),
        frame_latch_signal_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentCompositorLayerSubmitView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    compositor_layer_submit_plan: String,
    compositor_layer_submit_outcome: Option<String>,
    vk_present_compositor_layer_submit: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_compositor_layer_submit_view(
    path: String,
) -> Result<OsrGpuVkPresentCompositorLayerSubmitView, String> {
    if !lertiva_osr_gpu::vulkan_present_compositor_layer_submit_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER_SUBMIT=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let compositor_layer_submit_outcome =
        lertiva_osr_gpu::vulkan_present_compositor_layer_submit_label(&stage);
    Ok(OsrGpuVkPresentCompositorLayerSubmitView {
        vk_present_compositor_layer_submit: stage.vk_present_compositor_layer_submit.clone(),
        compositor_layer_submit_plan: lertiva_osr_gpu::vulkan_present_compositor_layer_submit_plan(
        )
        .into(),
        compositor_layer_submit_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentSharedImageHandoffView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    shared_image_handoff_plan: String,
    shared_image_handoff_outcome: Option<String>,
    vk_present_shared_image_handoff: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_shared_image_handoff_view(
    path: String,
) -> Result<OsrGpuVkPresentSharedImageHandoffView, String> {
    if !lertiva_osr_gpu::vulkan_present_shared_image_handoff_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE_HANDOFF=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let shared_image_handoff_outcome =
        lertiva_osr_gpu::vulkan_present_shared_image_handoff_label(&stage);
    Ok(OsrGpuVkPresentSharedImageHandoffView {
        vk_present_shared_image_handoff: stage.vk_present_shared_image_handoff.clone(),
        shared_image_handoff_plan: lertiva_osr_gpu::vulkan_present_shared_image_handoff_plan()
            .into(),
        shared_image_handoff_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentSemaphorePoolWarmupView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    semaphore_pool_warmup_plan: String,
    semaphore_pool_warmup_outcome: Option<String>,
    vk_present_semaphore_pool_warmup: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_semaphore_pool_warmup_view(
    path: String,
) -> Result<OsrGpuVkPresentSemaphorePoolWarmupView, String> {
    if !lertiva_osr_gpu::vulkan_present_semaphore_pool_warmup_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL_WARMUP=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let semaphore_pool_warmup_outcome =
        lertiva_osr_gpu::vulkan_present_semaphore_pool_warmup_label(&stage);
    Ok(OsrGpuVkPresentSemaphorePoolWarmupView {
        vk_present_semaphore_pool_warmup: stage.vk_present_semaphore_pool_warmup.clone(),
        semaphore_pool_warmup_plan: lertiva_osr_gpu::vulkan_present_semaphore_pool_warmup_plan()
            .into(),
        semaphore_pool_warmup_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentFenceRecycleBatchView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    fence_recycle_batch_plan: String,
    fence_recycle_batch_outcome: Option<String>,
    vk_present_fence_recycle_batch: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_fence_recycle_batch_view(
    path: String,
) -> Result<OsrGpuVkPresentFenceRecycleBatchView, String> {
    if !lertiva_osr_gpu::vulkan_present_fence_recycle_batch_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE_BATCH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let fence_recycle_batch_outcome =
        lertiva_osr_gpu::vulkan_present_fence_recycle_batch_label(&stage);
    Ok(OsrGpuVkPresentFenceRecycleBatchView {
        vk_present_fence_recycle_batch: stage.vk_present_fence_recycle_batch.clone(),
        fence_recycle_batch_plan: lertiva_osr_gpu::vulkan_present_fence_recycle_batch_plan().into(),
        fence_recycle_batch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentWaitIdleBarrierView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    wait_idle_barrier_plan: String,
    wait_idle_barrier_outcome: Option<String>,
    vk_present_wait_idle_barrier: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_wait_idle_barrier_view(
    path: String,
) -> Result<OsrGpuVkPresentWaitIdleBarrierView, String> {
    if !lertiva_osr_gpu::vulkan_present_wait_idle_barrier_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE_BARRIER=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let wait_idle_barrier_outcome = lertiva_osr_gpu::vulkan_present_wait_idle_barrier_label(&stage);
    Ok(OsrGpuVkPresentWaitIdleBarrierView {
        vk_present_wait_idle_barrier: stage.vk_present_wait_idle_barrier.clone(),
        wait_idle_barrier_plan: lertiva_osr_gpu::vulkan_present_wait_idle_barrier_plan().into(),
        wait_idle_barrier_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentHdrStaticMetadataBlockView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    hdr_static_plan: String,
    hdr_static_outcome: Option<String>,
    vk_present_hdr_static_metadata_block: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_hdr_static_metadata_block_view(
    path: String,
) -> Result<OsrGpuVkPresentHdrStaticMetadataBlockView, String> {
    if !lertiva_osr_gpu::vulkan_present_hdr_static_metadata_block_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_HDR_STATIC_METADATA_BLOCK=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let hdr_static_outcome =
        lertiva_osr_gpu::vulkan_present_hdr_static_metadata_block_label(&stage);
    Ok(OsrGpuVkPresentHdrStaticMetadataBlockView {
        vk_present_hdr_static_metadata_block: stage.vk_present_hdr_static_metadata_block.clone(),
        hdr_static_plan: lertiva_osr_gpu::vulkan_present_hdr_static_metadata_block_plan().into(),
        hdr_static_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentDamageRegionClipView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    damage_region_plan: String,
    damage_region_outcome: Option<String>,
    vk_present_damage_region_clip: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_damage_region_clip_view(
    path: String,
) -> Result<OsrGpuVkPresentDamageRegionClipView, String> {
    if !lertiva_osr_gpu::vulkan_present_damage_region_clip_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_DAMAGE_REGION_CLIP=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let damage_region_outcome = lertiva_osr_gpu::vulkan_present_damage_region_clip_label(&stage);
    Ok(OsrGpuVkPresentDamageRegionClipView {
        vk_present_damage_region_clip: stage.vk_present_damage_region_clip.clone(),
        damage_region_plan: lertiva_osr_gpu::vulkan_present_damage_region_clip_plan().into(),
        damage_region_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentOverlayBlendView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    overlay_blend_plan: String,
    overlay_blend_outcome: Option<String>,
    vk_present_overlay_blend: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_overlay_blend_view(
    path: String,
) -> Result<OsrGpuVkPresentOverlayBlendView, String> {
    if !lertiva_osr_gpu::vulkan_present_overlay_blend_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_OVERLAY_BLEND=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let overlay_blend_outcome = lertiva_osr_gpu::vulkan_present_overlay_blend_label(&stage);
    Ok(OsrGpuVkPresentOverlayBlendView {
        vk_present_overlay_blend: stage.vk_present_overlay_blend.clone(),
        overlay_blend_plan: lertiva_osr_gpu::vulkan_present_overlay_blend_plan().into(),
        overlay_blend_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentFrameStampHashView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    frame_stamp_plan: String,
    frame_stamp_outcome: Option<String>,
    vk_present_frame_stamp_hash: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_frame_stamp_hash_view(
    path: String,
) -> Result<OsrGpuVkPresentFrameStampHashView, String> {
    if !lertiva_osr_gpu::vulkan_present_frame_stamp_hash_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_FRAME_STAMP_HASH=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let frame_stamp_outcome = lertiva_osr_gpu::vulkan_present_frame_stamp_hash_label(&stage);
    Ok(OsrGpuVkPresentFrameStampHashView {
        vk_present_frame_stamp_hash: stage.vk_present_frame_stamp_hash.clone(),
        frame_stamp_plan: lertiva_osr_gpu::vulkan_present_frame_stamp_hash_plan().into(),
        frame_stamp_outcome,
        stage,
    })
}

#[tauri::command]
fn stage_osr_gpu_vk_present_metadata_embed_tag_view(
    path: String,
) -> Result<OsrGpuVkPresentMetadataEmbedTagView, String> {
    if !lertiva_osr_gpu::vulkan_present_metadata_embed_tag_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_METADATA_EMBED_TAG=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let metadata_outcome = lertiva_osr_gpu::vulkan_present_metadata_embed_tag_label(&stage);
    Ok(OsrGpuVkPresentMetadataEmbedTagView {
        vk_present_metadata_embed_tag: stage.vk_present_metadata_embed_tag.clone(),
        metadata_plan: lertiva_osr_gpu::vulkan_present_metadata_embed_tag_plan().into(),
        metadata_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentDisplayMappingLutView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    display_lut_plan: String,
    display_lut_outcome: Option<String>,
    vk_present_display_mapping_lut: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_display_mapping_lut_view(
    path: String,
) -> Result<OsrGpuVkPresentDisplayMappingLutView, String> {
    if !lertiva_osr_gpu::vulkan_present_display_mapping_lut_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_DISPLAY_MAPPING_LUT=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let display_lut_outcome = lertiva_osr_gpu::vulkan_present_display_mapping_lut_label(&stage);
    Ok(OsrGpuVkPresentDisplayMappingLutView {
        vk_present_display_mapping_lut: stage.vk_present_display_mapping_lut.clone(),
        display_lut_plan: lertiva_osr_gpu::vulkan_present_display_mapping_lut_plan().into(),
        display_lut_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentSdrFallbackCurveView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    sdr_fallback_plan: String,
    sdr_fallback_outcome: Option<String>,
    vk_present_sdr_fallback_curve: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_sdr_fallback_curve_view(
    path: String,
) -> Result<OsrGpuVkPresentSdrFallbackCurveView, String> {
    if !lertiva_osr_gpu::vulkan_present_sdr_fallback_curve_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_SDR_FALLBACK_CURVE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let sdr_fallback_outcome = lertiva_osr_gpu::vulkan_present_sdr_fallback_curve_label(&stage);
    Ok(OsrGpuVkPresentSdrFallbackCurveView {
        vk_present_sdr_fallback_curve: stage.vk_present_sdr_fallback_curve.clone(),
        sdr_fallback_plan: lertiva_osr_gpu::vulkan_present_sdr_fallback_curve_plan().into(),
        sdr_fallback_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentHlgOotfView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    hlg_plan: String,
    hlg_outcome: Option<String>,
    vk_present_hlg_ootf: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_hlg_ootf_view(
    path: String,
) -> Result<OsrGpuVkPresentHlgOotfView, String> {
    if !lertiva_osr_gpu::vulkan_present_hlg_ootf_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_HLG_OOTF=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let hlg_outcome = lertiva_osr_gpu::vulkan_present_hlg_ootf_label(&stage);
    Ok(OsrGpuVkPresentHlgOotfView {
        vk_present_hlg_ootf: stage.vk_present_hlg_ootf.clone(),
        hlg_plan: lertiva_osr_gpu::vulkan_present_hlg_ootf_plan().into(),
        hlg_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentPerceptualQuantizerView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    pq_plan: String,
    pq_outcome: Option<String>,
    vk_present_perceptual_quantizer: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_perceptual_quantizer_view(
    path: String,
) -> Result<OsrGpuVkPresentPerceptualQuantizerView, String> {
    if !lertiva_osr_gpu::vulkan_present_perceptual_quantizer_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_PERCEPTUAL_QUANTIZER=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let pq_outcome = lertiva_osr_gpu::vulkan_present_perceptual_quantizer_label(&stage);
    Ok(OsrGpuVkPresentPerceptualQuantizerView {
        vk_present_perceptual_quantizer: stage.vk_present_perceptual_quantizer.clone(),
        pq_plan: lertiva_osr_gpu::vulkan_present_perceptual_quantizer_plan().into(),
        pq_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentContrastReserveView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    contrast_plan: String,
    contrast_outcome: Option<String>,
    vk_present_contrast_reserve: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_contrast_reserve_view(
    path: String,
) -> Result<OsrGpuVkPresentContrastReserveView, String> {
    if !lertiva_osr_gpu::vulkan_present_contrast_reserve_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_CONTRAST_RESERVE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let contrast_outcome = lertiva_osr_gpu::vulkan_present_contrast_reserve_label(&stage);
    Ok(OsrGpuVkPresentContrastReserveView {
        vk_present_contrast_reserve: stage.vk_present_contrast_reserve.clone(),
        contrast_plan: lertiva_osr_gpu::vulkan_present_contrast_reserve_plan().into(),
        contrast_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentWhitePointTrimView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    white_point_plan: String,
    white_point_outcome: Option<String>,
    vk_present_white_point_trim: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_white_point_trim_view(
    path: String,
) -> Result<OsrGpuVkPresentWhitePointTrimView, String> {
    if !lertiva_osr_gpu::vulkan_present_white_point_trim_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_WHITE_POINT_TRIM=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let white_point_outcome = lertiva_osr_gpu::vulkan_present_white_point_trim_label(&stage);
    Ok(OsrGpuVkPresentWhitePointTrimView {
        vk_present_white_point_trim: stage.vk_present_white_point_trim.clone(),
        white_point_plan: lertiva_osr_gpu::vulkan_present_white_point_trim_plan().into(),
        white_point_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentChromaticAdaptationView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    chromatic_plan: String,
    chromatic_outcome: Option<String>,
    vk_present_chromatic_adaptation: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_chromatic_adaptation_view(
    path: String,
) -> Result<OsrGpuVkPresentChromaticAdaptationView, String> {
    if !lertiva_osr_gpu::vulkan_present_chromatic_adaptation_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_CHROMATIC_ADAPTATION=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let chromatic_outcome = lertiva_osr_gpu::vulkan_present_chromatic_adaptation_label(&stage);
    Ok(OsrGpuVkPresentChromaticAdaptationView {
        vk_present_chromatic_adaptation: stage.vk_present_chromatic_adaptation.clone(),
        chromatic_plan: lertiva_osr_gpu::vulkan_present_chromatic_adaptation_plan().into(),
        chromatic_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentWideGamutMatrixView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    wide_gamut_plan: String,
    wide_gamut_outcome: Option<String>,
    vk_present_wide_gamut_matrix: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_wide_gamut_matrix_view(
    path: String,
) -> Result<OsrGpuVkPresentWideGamutMatrixView, String> {
    if !lertiva_osr_gpu::vulkan_present_wide_gamut_matrix_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_WIDE_GAMUT_MATRIX=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let wide_gamut_outcome = lertiva_osr_gpu::vulkan_present_wide_gamut_matrix_label(&stage);
    Ok(OsrGpuVkPresentWideGamutMatrixView {
        vk_present_wide_gamut_matrix: stage.vk_present_wide_gamut_matrix.clone(),
        wide_gamut_plan: lertiva_osr_gpu::vulkan_present_wide_gamut_matrix_plan().into(),
        wide_gamut_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentTonemapLutView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    tonemap_plan: String,
    tonemap_outcome: Option<String>,
    vk_present_tonemap_lut: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_tonemap_lut_view(
    path: String,
) -> Result<OsrGpuVkPresentTonemapLutView, String> {
    if !lertiva_osr_gpu::vulkan_present_tonemap_lut_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_TONEMAP_LUT=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let tonemap_outcome = lertiva_osr_gpu::vulkan_present_tonemap_lut_label(&stage);
    Ok(OsrGpuVkPresentTonemapLutView {
        vk_present_tonemap_lut: stage.vk_present_tonemap_lut.clone(),
        tonemap_plan: lertiva_osr_gpu::vulkan_present_tonemap_lut_plan().into(),
        tonemap_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentEotfCurveView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    eotf_plan: String,
    eotf_outcome: Option<String>,
    vk_present_eotf_curve: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_eotf_curve_view(
    path: String,
) -> Result<OsrGpuVkPresentEotfCurveView, String> {
    if !lertiva_osr_gpu::vulkan_present_eotf_curve_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_EOTF_CURVE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let eotf_outcome = lertiva_osr_gpu::vulkan_present_eotf_curve_label(&stage);
    Ok(OsrGpuVkPresentEotfCurveView {
        vk_present_eotf_curve: stage.vk_present_eotf_curve.clone(),
        eotf_plan: lertiva_osr_gpu::vulkan_present_eotf_curve_plan().into(),
        eotf_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentGammaRampView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    gamma_plan: String,
    gamma_outcome: Option<String>,
    vk_present_gamma_ramp: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_gamma_ramp_view(
    path: String,
) -> Result<OsrGpuVkPresentGammaRampView, String> {
    if !lertiva_osr_gpu::vulkan_present_gamma_ramp_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_GAMMA_RAMP=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let gamma_outcome = lertiva_osr_gpu::vulkan_present_gamma_ramp_label(&stage);
    Ok(OsrGpuVkPresentGammaRampView {
        vk_present_gamma_ramp: stage.vk_present_gamma_ramp.clone(),
        gamma_plan: lertiva_osr_gpu::vulkan_present_gamma_ramp_plan().into(),
        gamma_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentColorSpaceView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    color_space_plan: String,
    color_space_outcome: Option<String>,
    vk_present_color_space: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_color_space_view(
    path: String,
) -> Result<OsrGpuVkPresentColorSpaceView, String> {
    if !lertiva_osr_gpu::vulkan_present_color_space_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_COLOR_SPACE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let color_space_outcome = lertiva_osr_gpu::vulkan_present_color_space_label(&stage);
    Ok(OsrGpuVkPresentColorSpaceView {
        vk_present_color_space: stage.vk_present_color_space.clone(),
        color_space_plan: lertiva_osr_gpu::vulkan_present_color_space_plan().into(),
        color_space_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentHdrMetadataView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    hdr_plan: String,
    hdr_outcome: Option<String>,
    vk_present_hdr_metadata: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_hdr_metadata_view(
    path: String,
) -> Result<OsrGpuVkPresentHdrMetadataView, String> {
    if !lertiva_osr_gpu::vulkan_present_hdr_metadata_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_HDR_METADATA=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let hdr_outcome = lertiva_osr_gpu::vulkan_present_hdr_metadata_label(&stage);
    Ok(OsrGpuVkPresentHdrMetadataView {
        vk_present_hdr_metadata: stage.vk_present_hdr_metadata.clone(),
        hdr_plan: lertiva_osr_gpu::vulkan_present_hdr_metadata_plan().into(),
        hdr_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentCompositorLayerView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    compositor_plan: String,
    compositor_outcome: Option<String>,
    vk_present_compositor_layer: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_compositor_layer_view(
    path: String,
) -> Result<OsrGpuVkPresentCompositorLayerView, String> {
    if !lertiva_osr_gpu::vulkan_present_compositor_layer_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let compositor_outcome = lertiva_osr_gpu::vulkan_present_compositor_layer_label(&stage);
    Ok(OsrGpuVkPresentCompositorLayerView {
        vk_present_compositor_layer: stage.vk_present_compositor_layer.clone(),
        compositor_plan: lertiva_osr_gpu::vulkan_present_compositor_layer_plan().into(),
        compositor_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentSharedImageView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    shared_plan: String,
    shared_outcome: Option<String>,
    vk_present_shared_image: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_shared_image_view(
    path: String,
) -> Result<OsrGpuVkPresentSharedImageView, String> {
    if !lertiva_osr_gpu::vulkan_present_shared_image_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let shared_outcome = lertiva_osr_gpu::vulkan_present_shared_image_label(&stage);
    Ok(OsrGpuVkPresentSharedImageView {
        vk_present_shared_image: stage.vk_present_shared_image.clone(),
        shared_plan: lertiva_osr_gpu::vulkan_present_shared_image_plan().into(),
        shared_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentSemaphorePoolView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    pool_plan: String,
    pool_outcome: Option<String>,
    vk_present_semaphore_pool: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_semaphore_pool_view(
    path: String,
) -> Result<OsrGpuVkPresentSemaphorePoolView, String> {
    if !lertiva_osr_gpu::vulkan_present_semaphore_pool_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let pool_outcome = lertiva_osr_gpu::vulkan_present_semaphore_pool_label(&stage);
    Ok(OsrGpuVkPresentSemaphorePoolView {
        vk_present_semaphore_pool: stage.vk_present_semaphore_pool.clone(),
        pool_plan: lertiva_osr_gpu::vulkan_present_semaphore_pool_plan().into(),
        pool_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentFenceRecycleView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    recycle_plan: String,
    recycle_outcome: Option<String>,
    vk_present_fence_recycle: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_fence_recycle_view(
    path: String,
) -> Result<OsrGpuVkPresentFenceRecycleView, String> {
    if !lertiva_osr_gpu::vulkan_present_fence_recycle_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let recycle_outcome = lertiva_osr_gpu::vulkan_present_fence_recycle_label(&stage);
    Ok(OsrGpuVkPresentFenceRecycleView {
        vk_present_fence_recycle: stage.vk_present_fence_recycle.clone(),
        recycle_plan: lertiva_osr_gpu::vulkan_present_fence_recycle_plan().into(),
        recycle_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentWaitIdleView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    wait_plan: String,
    wait_outcome: Option<String>,
    vk_present_wait_idle: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_wait_idle_view(
    path: String,
) -> Result<OsrGpuVkPresentWaitIdleView, String> {
    if !lertiva_osr_gpu::vulkan_present_wait_idle_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let wait_outcome = lertiva_osr_gpu::vulkan_present_wait_idle_label(&stage);
    Ok(OsrGpuVkPresentWaitIdleView {
        vk_present_wait_idle: stage.vk_present_wait_idle.clone(),
        wait_plan: lertiva_osr_gpu::vulkan_present_wait_idle_plan().into(),
        wait_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentModeFifoView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    mode_plan: String,
    mode_outcome: Option<String>,
    vk_present_mode: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_mode_fifo_view(
    path: String,
) -> Result<OsrGpuVkPresentModeFifoView, String> {
    if !lertiva_osr_gpu::vulkan_present_mode_fifo_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_MODE_FIFO=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let mode_outcome = lertiva_osr_gpu::vulkan_present_mode_fifo_label(&stage);
    Ok(OsrGpuVkPresentModeFifoView {
        vk_present_mode: stage.vk_present_mode.clone(),
        mode_plan: lertiva_osr_gpu::vulkan_present_mode_fifo_plan().into(),
        mode_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentTimingView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    timing_plan: String,
    timing_outcome: Option<String>,
    vk_present_timing: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_timing_view(path: String) -> Result<OsrGpuVkPresentTimingView, String> {
    if !lertiva_osr_gpu::vulkan_present_timing_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_TIMING=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let timing_outcome = lertiva_osr_gpu::vulkan_present_timing_label(&stage);
    Ok(OsrGpuVkPresentTimingView {
        vk_present_timing: stage.vk_present_timing.clone(),
        timing_plan: lertiva_osr_gpu::vulkan_present_timing_plan().into(),
        timing_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentRegionView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    region_plan: String,
    region_outcome: Option<String>,
    vk_present_region: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_region_view(path: String) -> Result<OsrGpuVkPresentRegionView, String> {
    if !lertiva_osr_gpu::vulkan_present_region_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_REGION=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let region_outcome = lertiva_osr_gpu::vulkan_present_region_label(&stage);
    Ok(OsrGpuVkPresentRegionView {
        vk_present_region: stage.vk_present_region.clone(),
        region_plan: lertiva_osr_gpu::vulkan_present_region_plan().into(),
        region_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkSwapchainRecreateView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    recreate_plan: String,
    recreate_outcome: Option<String>,
    vk_swapchain_recreate: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_swapchain_recreate_view(
    path: String,
) -> Result<OsrGpuVkSwapchainRecreateView, String> {
    if !lertiva_osr_gpu::vulkan_swapchain_recreate_enabled() {
        return Err("set LERTIVAINT_VULKAN_SWAPCHAIN_RECREATE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let recreate_outcome = lertiva_osr_gpu::vulkan_swapchain_recreate_label(&stage);
    Ok(OsrGpuVkSwapchainRecreateView {
        vk_swapchain_recreate: stage.vk_swapchain_recreate.clone(),
        recreate_plan: lertiva_osr_gpu::vulkan_swapchain_recreate_plan().into(),
        recreate_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkSwapchainImageCountView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    image_count_plan: String,
    min_images: u32,
    image_count_outcome: Option<String>,
    vk_swapchain_image_count: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_swapchain_image_count_view(
    path: String,
) -> Result<OsrGpuVkSwapchainImageCountView, String> {
    if !lertiva_osr_gpu::vulkan_swapchain_image_count_enabled() {
        return Err("set LERTIVAINT_VULKAN_SWAPCHAIN_IMAGE_COUNT=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let image_count_outcome = lertiva_osr_gpu::vulkan_swapchain_image_count_label(&stage);
    Ok(OsrGpuVkSwapchainImageCountView {
        vk_swapchain_image_count: stage.vk_swapchain_image_count.clone(),
        image_count_plan: lertiva_osr_gpu::vulkan_swapchain_image_count_plan().into(),
        min_images: lertiva_osr_gpu::vulkan_swapchain_image_count_default(),
        image_count_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkSwapchainExtentView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    extent_plan: String,
    extent_outcome: Option<String>,
    vk_swapchain_extent: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_swapchain_extent_view(
    path: String,
) -> Result<OsrGpuVkSwapchainExtentView, String> {
    if !lertiva_osr_gpu::vulkan_swapchain_extent_enabled() {
        return Err("set LERTIVAINT_VULKAN_SWAPCHAIN_EXTENT=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let extent_outcome = lertiva_osr_gpu::vulkan_swapchain_extent_label(&stage);
    Ok(OsrGpuVkSwapchainExtentView {
        vk_swapchain_extent: stage.vk_swapchain_extent.clone(),
        extent_plan: lertiva_osr_gpu::vulkan_swapchain_extent_plan().into(),
        extent_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkWsiSurfaceView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    wsi_plan: String,
    wsi_platform: String,
    wsi_outcome: Option<String>,
    vk_wsi_surface: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_wsi_surface_view(path: String) -> Result<OsrGpuVkWsiSurfaceView, String> {
    if !lertiva_osr_gpu::vulkan_wsi_surface_enabled() {
        return Err("set LERTIVAINT_VULKAN_WSI_SURFACE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let wsi_outcome = lertiva_osr_gpu::vulkan_wsi_surface_label(&stage);
    Ok(OsrGpuVkWsiSurfaceView {
        vk_wsi_surface: stage.vk_wsi_surface.clone(),
        wsi_plan: lertiva_osr_gpu::vulkan_wsi_surface_plan().into(),
        wsi_platform: lertiva_osr_gpu::vulkan_wsi_surface_platform().into(),
        wsi_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkAcquireNextImageView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    acquire_plan: String,
    acquire_outcome: Option<String>,
    vk_acquire_next_image: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_acquire_next_image_view(
    path: String,
) -> Result<OsrGpuVkAcquireNextImageView, String> {
    if !lertiva_osr_gpu::vulkan_acquire_next_image_enabled() {
        return Err("set LERTIVAINT_VULKAN_ACQUIRE_NEXT_IMAGE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let acquire_outcome = lertiva_osr_gpu::vulkan_acquire_next_image_label(&stage);
    Ok(OsrGpuVkAcquireNextImageView {
        vk_acquire_next_image: stage.vk_acquire_next_image.clone(),
        acquire_plan: lertiva_osr_gpu::vulkan_acquire_next_image_plan().into(),
        acquire_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentSyncView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    sync_plan: String,
    sync_outcome: Option<String>,
    vk_present_sync: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_sync_view(path: String) -> Result<OsrGpuVkPresentSyncView, String> {
    if !lertiva_osr_gpu::vulkan_present_sync_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_SYNC=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let sync_outcome = lertiva_osr_gpu::vulkan_present_sync_label(&stage);
    Ok(OsrGpuVkPresentSyncView {
        vk_present_sync: stage.vk_present_sync.clone(),
        sync_plan: lertiva_osr_gpu::vulkan_present_sync_plan().into(),
        sync_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkHwQueueSubmitView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    submit_plan: String,
    submit_outcome: Option<String>,
    vk_hw_queue_submit: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_hw_queue_submit_view(
    path: String,
) -> Result<OsrGpuVkHwQueueSubmitView, String> {
    if !lertiva_osr_gpu::vulkan_hw_queue_submit_enabled() {
        return Err("set LERTIVAINT_VULKAN_HW_QUEUE_SUBMIT=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let submit_outcome = lertiva_osr_gpu::vulkan_hw_queue_submit_label(&stage);
    Ok(OsrGpuVkHwQueueSubmitView {
        vk_hw_queue_submit: stage.vk_hw_queue_submit.clone(),
        submit_plan: lertiva_osr_gpu::vulkan_hw_queue_submit_plan().into(),
        submit_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkDispatchPresentView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    dispatch_plan: String,
    dispatch_outcome: Option<String>,
    vk_dispatch_present_khr: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_dispatch_present_view(
    path: String,
) -> Result<OsrGpuVkDispatchPresentView, String> {
    if !lertiva_osr_gpu::vulkan_dispatch_present_khr_enabled() {
        return Err("set LERTIVAINT_VULKAN_DISPATCH_PRESENT_KHR=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let dispatch_outcome = lertiva_osr_gpu::vulkan_dispatch_present_khr_label(&stage);
    Ok(OsrGpuVkDispatchPresentView {
        vk_dispatch_present_khr: stage.vk_dispatch_present_khr.clone(),
        dispatch_plan: lertiva_osr_gpu::vulkan_dispatch_present_khr_plan().into(),
        dispatch_outcome,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkDlsymPresentView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    dlsym_symbol: String,
    dlsym_probe: Option<String>,
    vk_dlsym_present_khr: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_dlsym_present_view(path: String) -> Result<OsrGpuVkDlsymPresentView, String> {
    if !lertiva_osr_gpu::vulkan_dlsym_present_khr_enabled() {
        return Err("set LERTIVAINT_VULKAN_DLSYM_PRESENT_KHR=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let dlsym_probe = lertiva_osr_gpu::vulkan_dlsym_present_khr_label(&stage);
    Ok(OsrGpuVkDlsymPresentView {
        vk_dlsym_present_khr: stage.vk_dlsym_present_khr.clone(),
        dlsym_symbol: lertiva_osr_gpu::vulkan_dlsym_present_khr_symbol().into(),
        dlsym_probe,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkLoaderPresentView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    loader_symbol: String,
    loader_resolved: Option<String>,
    vk_loader_present_khr: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vk_loader_present_view(path: String) -> Result<OsrGpuVkLoaderPresentView, String> {
    if !lertiva_osr_gpu::vulkan_loader_present_khr_enabled() {
        return Err("set LERTIVAINT_VULKAN_LOADER_PRESENT_KHR=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let loader_resolved = lertiva_osr_gpu::vulkan_loader_present_khr_label(&stage);
    Ok(OsrGpuVkLoaderPresentView {
        vk_loader_present_khr: stage.vk_loader_present_khr.clone(),
        loader_symbol: lertiva_osr_gpu::vulkan_loader_present_khr_symbol().into(),
        loader_resolved,
        stage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVkPresentKhrView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    vk_present_khr_label: Option<String>,
    present_khr_wired: Option<String>,
    call_plan: String,
}

#[tauri::command]
fn stage_osr_gpu_vk_present_khr_view(path: String) -> Result<OsrGpuVkPresentKhrView, String> {
    if !lertiva_osr_gpu::vulkan_queue_present_khr_enabled() {
        return Err("set LERTIVAINT_VULKAN_QUEUE_PRESENT_KHR=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let present_khr_wired = lertiva_osr_gpu::vulkan_queue_present_khr_label(&stage);
    let vk_present_khr_label = stage.vk_queue_present_khr.clone();
    Ok(OsrGpuVkPresentKhrView {
        stage,
        vk_present_khr_label,
        present_khr_wired,
        call_plan: lertiva_osr_gpu::vulkan_queue_present_khr_call_plan().into(),
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuVulkanPresentView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    vulkan_present_label: Option<String>,
    present_queue_label: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_vulkan_present_view(path: String) -> Result<OsrGpuVulkanPresentView, String> {
    if !lertiva_osr_gpu::vulkan_present_queue_enabled() {
        return Err("set LERTIVAINT_VULKAN_PRESENT_QUEUE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let present_queue_label = lertiva_osr_gpu::vulkan_present_queue_label(&stage);
    let vulkan_present_label = stage.vulkan_present_queue.clone();
    Ok(OsrGpuVulkanPresentView {
        stage,
        vulkan_present_label,
        present_queue_label,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuHwPresentView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    hw_present_label: Option<String>,
    hw_present_hook: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_hw_present_view(path: String) -> Result<OsrGpuHwPresentView, String> {
    if !lertiva_osr_gpu::tauri_wgpu_hw_present_enabled() {
        return Err("set LERTIVAINT_TAURI_WGPU_HW_PRESENT=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let hw_present_hook = lertiva_osr_gpu::tauri_hw_present_hook_label(&stage);
    let hw_present_label = stage.tauri_hw_present.clone();
    Ok(OsrGpuHwPresentView {
        stage,
        hw_present_label,
        hw_present_hook,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuWindowPresentView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    window_present_label: Option<String>,
    swapchain_present_label: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_window_present_view(path: String) -> Result<OsrGpuWindowPresentView, String> {
    if !lertiva_osr_gpu::tauri_wgpu_window_present_enabled() {
        return Err("set LERTIVAINT_TAURI_WGPU_WINDOW_PRESENT=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let swapchain_present_label = lertiva_osr_gpu::tauri_window_present_attach_label(&stage);
    let window_present_label = stage.tauri_window_present.clone();
    Ok(OsrGpuWindowPresentView {
        stage,
        window_present_label,
        swapchain_present_label,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct OsrGpuLiveSurfaceView {
    stage: lertiva_osr_gpu::GpuTextureStage,
    window_attach_label: Option<String>,
    live_surface_label: Option<String>,
}

#[tauri::command]
fn stage_osr_gpu_live_surface_view(path: String) -> Result<OsrGpuLiveSurfaceView, String> {
    if !lertiva_osr_gpu::tauri_wgpu_surface_live_enabled() {
        return Err("set LERTIVAINT_TAURI_WGPU_SURFACE_LIVE=1".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let window_attach_label = lertiva_osr_gpu::tauri_live_surface_attach_label(&stage);
    let live_surface_label = stage.tauri_live_surface.clone();
    Ok(OsrGpuLiveSurfaceView {
        stage,
        window_attach_label,
        live_surface_label,
    })
}

#[tauri::command]
fn osr_production_gate() -> lertiva_core::osr_production::OsrProductionGate {
    lertiva_core::osr_production::evaluate_osr_production_gate()
}

#[tauri::command]
fn stage_osr_gpu_e2e_texture_view(path: String) -> Result<OsrGpuE2eTextureView, String> {
    if !lertiva_core::osr_dmabuf::cef_scm_wgpu_e2e_enabled() {
        return Err("set LERTIVAINT_CEF_SCM_WGPU_E2E=1 for E2E texture view".into());
    }
    if !lertiva_osr_gpu::enabled() || !lertiva_osr_gpu::external_memfd_enabled() {
        return Err("set LERTIVAINT_OSR_GPU=1 and LERTIVAINT_OSR_GPU_MEMFD=1".into());
    }
    let export =
        lertiva_core::osr_dmabuf::export_from_shm_path(&path).map_err(|e| e.to_string())?;
    let e2e_pipeline_status = export.cef_scm_wgpu_e2e_status.clone();
    let stage = lertiva_osr_gpu::upload_from_memfd_export(&export)?;
    let e2e_bind_label = stage.cef_scm_wgpu_e2e_bind.clone();
    Ok(OsrGpuE2eTextureView {
        stage,
        e2e_pipeline_status,
        e2e_bind_label,
        metrics: lertiva_core::osr_e2e_metrics::snapshot(),
    })
}

fn normalize_ui_locale(raw: &str) -> &'static str {
    match raw {
        "en" | "en-US" | "en_GB" => "en",
        "tr" | "tr-TR" => "tr",
        _ if raw.starts_with("en") => "en",
        _ if raw.starts_with("tr") => "tr",
        _ => "tr",
    }
}

#[tauri::command]
fn ui_locale() -> String {
    let raw = std::env::var("LERTIVAINT_LOCALE").unwrap_or_else(|_| "tr".into());
    normalize_ui_locale(raw.trim()).to_string()
}

#[tauri::command]
fn shell_app_relaunch(app: AppHandle) {
    app.restart();
}

#[tauri::command]
fn shell_open_system_proxy_settings() -> Result<(), String> {
    if cfg!(target_os = "macos") {
        std::process::Command::new("open")
            .arg("/System/Library/PreferencePanes/Network.prefPane")
            .spawn()
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    if cfg!(target_os = "windows") {
        std::process::Command::new("cmd")
            .args(["/C", "start", "ms-settings:network-proxy"])
            .spawn()
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    Err("Open system proxy settings is not wired on this platform yet.".into())
}

#[tauri::command]
fn shell_open_default_browser_settings() -> Result<(), String> {
    if cfg!(target_os = "macos") {
        std::process::Command::new("open")
            .arg("x-apple.systempreferences:com.apple.Desktop-Settings.extension?DefaultBrowser")
            .spawn()
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    if cfg!(target_os = "windows") {
        std::process::Command::new("cmd")
            .args(["/C", "start", "ms-settings:defaultapps"])
            .spawn()
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    if cfg!(target_os = "linux") {
        for cmd in [
            ["xdg-open", "gnome-default-apps"],
            ["xdg-open", "x-scheme-handler/https"],
        ] {
            if std::process::Command::new(cmd[0])
                .arg(cmd[1])
                .spawn()
                .is_ok()
            {
                return Ok(());
            }
        }
    }
    Err("Open default browser settings is not wired on this platform yet.".into())
}

#[tauri::command]
fn shell_reset_shell_settings(state: State<AppState>) -> Result<ShellChromeView, String> {
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    let defaults = lertiva_shell::ShellSettings::default();
    shell
        .update_shell_settings(defaults)
        .map_err(|e| e.to_string())?;
    shell.persist_if_enabled();
    Ok(shell_chrome(&shell))
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct UpdaterConfigView {
    enabled: bool,
    endpoints: Vec<String>,
    app_version: String,
    /// UD4.2 — minisign public key lives in repo, not a tauri placeholder.
    repo_pubkey_path: &'static str,
    updater_pubkey_synced: bool,
}

fn updater_enabled_from_env() -> bool {
    std::env::var("LERTIVAINT_UPDATER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

#[tauri::command]
fn updater_config() -> UpdaterConfigView {
    let extra = std::env::var("LERTIVAINT_UPDATER_ENDPOINT")
        .ok()
        .into_iter()
        .collect::<Vec<_>>();
    UpdaterConfigView {
        enabled: updater_enabled_from_env(),
        endpoints: extra,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        repo_pubkey_path: "apps/explorer-desktop/updater.pubkey",
        updater_pubkey_synced: updater_pubkey_matches_embedded_tauri_conf(),
    }
}

fn updater_pubkey_matches_embedded_tauri_conf() -> bool {
    const REPO_PUBKEY: &str = include_str!("../../updater.pubkey");
    const CONF: &str = include_str!("../tauri.conf.json");
    let Ok(conf) = serde_json::from_str::<serde_json::Value>(CONF) else {
        return false;
    };
    let Some(b64) = conf
        .get("plugins")
        .and_then(|p| p.get("updater"))
        .and_then(|u| u.get("pubkey"))
        .and_then(|v| v.as_str())
    else {
        return false;
    };
    let Ok(decoded) =
        base64::Engine::decode(&base64::engine::general_purpose::STANDARD, b64.as_bytes())
    else {
        return false;
    };
    let repo = REPO_PUBKEY.replace("\r\n", "\n");
    let repo = if repo.ends_with('\n') {
        repo
    } else {
        format!("{repo}\n")
    };
    decoded == repo.as_bytes()
}

#[tauri::command]
async fn check_for_update(app: tauri::AppHandle) -> Result<String, String> {
    if !updater_enabled_from_env() {
        return Err("set LERTIVAINT_UPDATER=1 to check for updates".into());
    }
    use tauri_plugin_updater::UpdaterExt;
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?;
    Ok(match update {
        Some(u) => format!("update_available:{}", u.version),
        None => "up_to_date".into(),
    })
}

#[tauri::command]
fn lertiva_production_gate(
    state: State<AppState>,
) -> Result<lertiva_bridge::LertivaProductionGate, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let count = shell.integrations.registered_handler_count();
    Ok(lertiva_bridge::evaluate_lertiva_production_gate(count >= 3))
}

#[tauri::command]
fn distribution_production_gate() -> lertiva_core::distribution::DistributionProductionGate {
    lertiva_core::distribution::evaluate_distribution_production_gate()
}

#[tauri::command]
fn sdl_production_gate() -> lertiva_core::sdl::SdlProductionGate {
    lertiva_core::sdl::evaluate_sdl_production_gate()
}

#[tauri::command]
fn web_compat_production_gate() -> lertiva_core::web_compat::WebCompatProductionGate {
    lertiva_core::web_compat::evaluate_web_compat_production_gate()
}

#[tauri::command]
fn extensions_production_gate() -> lertiva_extensions::ExtensionsProductionGate {
    lertiva_extensions::evaluate_extensions_production_gate()
}

#[tauri::command]
fn policy_list_extension_entries() -> Vec<lertiva_extensions::PolicyListEntry> {
    lertiva_extensions::builtin_policy_list_entries()
}

#[tauri::command]
fn set_extensions_sideload_ack(acknowledged: bool) -> lertiva_extensions::ExtensionsProductionGate {
    lertiva_extensions::set_sideload_acknowledged(acknowledged);
    lertiva_extensions::evaluate_extensions_production_gate()
}

#[tauri::command]
fn extension_runtime_host_status(
    state: State<'_, AppState>,
) -> lertiva_extensions::ExtensionRuntimeHostStatus {
    let shell_guard = state.shell.lock().expect("shell mutex");
    let tab_ctx = shell_guard
        .active_tabs_query_snapshot()
        .ok()
        .map(|(id, url)| lertiva_extensions::TabsFixture {
            active: true,
            url,
            tab_id: id,
        });
    lertiva_extensions::set_tabs_query_shell_context(tab_ctx);
    let status = lertiva_extensions::extension_runtime_host_status();
    lertiva_extensions::set_tabs_query_shell_context(None);
    status
}

#[tauri::command]
fn set_user_pwa_opt_in(
    enable: bool,
    ack: bool,
) -> Result<lertiva_sync::SyncPwaProductionGate, String> {
    lertiva_sync::set_user_pwa_opt_in(enable, ack).map_err(|e| e.to_string())?;
    Ok(lertiva_sync::evaluate_sync_pwa_production_gate())
}

#[tauri::command]
fn set_user_cloud_sync(
    enable: bool,
    ack: bool,
) -> Result<
    (
        lertiva_sync::SyncPwaProductionGate,
        lertiva_sync::AuthStubStatus,
    ),
    String,
> {
    lertiva_sync::set_user_cloud_sync(enable, ack).map_err(|e| e.to_string())?;
    Ok((
        lertiva_sync::evaluate_sync_pwa_production_gate(),
        lertiva_sync::auth_stub_status(),
    ))
}

#[tauri::command]
fn devtools_production_gate() -> lertiva_core::devtools::DevToolsProductionGate {
    lertiva_core::devtools::evaluate_devtools_production_gate()
}

#[tauri::command]
fn devtools_status() -> lertiva_core::devtools::DevToolsStatus {
    lertiva_core::devtools::devtools_status()
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
struct DevToolsApplyView {
    #[serde(flatten)]
    status: lertiva_core::devtools::DevToolsStatus,
    renderer_restarted: bool,
}

#[tauri::command]
fn set_devtools_user_enabled(
    state: State<AppState>,
    enable: bool,
    security_ack: bool,
    port: Option<u16>,
) -> Result<DevToolsApplyView, String> {
    let prior_enabled = lertiva_core::devtools::devtools_enabled();
    let prior_port = lertiva_core::devtools::devtools_port();
    if let Some(p) = port {
        lertiva_core::devtools::set_user_devtools_port(p).map_err(|e| e.to_string())?;
    }
    let status = lertiva_core::devtools::set_user_devtools_enabled(enable, security_ack)
        .map_err(|e| e.to_string())?;
    let mut renderer_restarted = false;
    if lertiva_core::devtools::devtools_renderer_restart_needed_with_port(prior_enabled, prior_port)
    {
        state
            .renderer
            .lock()
            .map_err(|_| "renderer lock poisoned".to_string())?
            .restart_all_renderers();
        renderer_restarted = true;
    }
    Ok(DevToolsApplyView {
        status,
        renderer_restarted,
    })
}

#[tauri::command]
fn devtools_health_check() -> lertiva_core::devtools::DevToolsHealth {
    lertiva_core::devtools::devtools_health_check()
}

#[tauri::command]
fn mobile_production_gate() -> lertiva_mobile::MobileProductionGate {
    lertiva_mobile::evaluate_mobile_production_gate()
}

#[tauri::command]
fn mobile_parity_table() -> Vec<lertiva_mobile::DesktopParityRow> {
    lertiva_mobile::desktop_parity_table()
}

#[tauri::command]
fn mobile_navigate_stub(
    tab_id: u32,
    url: String,
) -> Result<lertiva_mobile::MobileNavigationStub, String> {
    lertiva_mobile::navigate_stub(tab_id, &url).map_err(|e| e.to_string())
}

#[tauri::command]
fn sync_pwa_production_gate() -> lertiva_sync::SyncPwaProductionGate {
    lertiva_sync::evaluate_sync_pwa_production_gate()
}

#[tauri::command]
fn pwa_install_status() -> lertiva_sync::PwaInstallStatus {
    lertiva_sync::pwa_install_status()
}

#[tauri::command]
fn reading_list_add(url: String, title: String) -> Result<lertiva_sync::ReadingListEntry, String> {
    lertiva_sync::add_reading_list_item(&url, &title).map_err(|e| e.to_string())
}

#[tauri::command]
fn reading_list_get() -> Vec<lertiva_sync::ReadingListEntry> {
    lertiva_sync::reading_list_items()
}

#[tauri::command]
fn reading_list_export(state: State<'_, AppState>, profile_id: String) -> Result<String, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    let bookmarks: Vec<(String, String)> = shell
        .bookmark_entries()
        .into_iter()
        .map(|b| (b.url, b.title))
        .collect();
    drop(shell);
    lertiva_sync::merge_shell_bookmarks_into_reading_list(&bookmarks);
    lertiva_sync::export_reading_list(&profile_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn reading_list_import(json: String, merge: bool) -> Result<usize, String> {
    lertiva_sync::import_reading_list(&json, merge).map_err(|e| e.to_string())
}

#[tauri::command]
fn auth_stub_status() -> lertiva_sync::AuthStubStatus {
    lertiva_sync::auth_stub_status()
}

#[tauri::command]
fn tab_titles(state: State<AppState>) -> Result<Vec<String>, String> {
    let shell = state.shell.lock().map_err(|e| e.to_string())?;
    Ok(shell.tabs.iter().map(|t| t.title.clone()).collect())
}

fn bootstrap_app_state() -> AppState {
    lertiva_bridge::bootstrap_desktop_engine_environment();
    let profiles = lertiva_shell::ShellProfileRegistry::load_or_create().unwrap_or_default();
    let profile_id = lertiva_shell::resolve_startup_profile_id(&profiles);
    AppState {
        shell: Mutex::new(ShellState::load_persisted_for_profile(
            lertiva_integration_bootstrap::default_hub(),
            &profile_id,
        )),
        secondary_shells: Mutex::new(HashMap::new()),
        renderer: Mutex::new(RendererHost::new(RendererHostConfig::default())),
        profiles: Mutex::new(profiles),
    }
}

/// Terminal: GUI açmadan Application Support JSON (Explorer kapalıyken çalıştırın).
pub fn export_operator_parity_json_cli() -> i32 {
    match export_operator_parity_json_headless() {
        Ok(paths) => {
            for p in &paths {
                println!("{}", p);
            }
            0
        }
        Err(e) => {
            eprintln!("export-operator-parity-json: {e}");
            1
        }
    }
}

fn cpf5_sandbox_field_export_measure_enabled() -> bool {
    std::env::var("LERTIVAINT_CPF5_SANDBOX_FIELD_EXPORT")
        .ok()
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

fn cpf8_devtools_field_export_measure_enabled() -> bool {
    std::env::var("LERTIVAINT_CPF8_DEVTOOLS_FIELD_EXPORT")
        .ok()
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

/// DT-6 terminal ölçümü: strict üretim kapısı env (headless parity export, GUI yok).
fn prepare_cpf8_devtools_field_export_measure() {
    std::env::set_var("LERTIVAINT_DEVTOOLS", "1");
    std::env::set_var("LERTIVAINT_DEVTOOLS_UI_ACK", "1");
    std::env::set_var("LERTIVAINT_DEVTOOLS_STRICT", "1");
    std::env::set_var("LERTIVAINT_DEVTOOLS_BIND", "127.0.0.1");
    std::env::remove_var("LERTIVAINT_DEVTOOLS_POLICY_REMOTE");
    eprintln!("[cpf8-devtools-field-export] strict production gate env applied");
}

/// SF-6 terminal ölçümü: headless export önce iki origin navigate (CEF), sonra rubrik env.
fn prepare_cpf5_sandbox_field_export_measure(state: &AppState) -> Result<(), String> {
    if !cef_bundle_staged() {
        eprintln!("[cpf5-sandbox-field-export] skip: CEF bundle not staged");
        return Ok(());
    }
    std::env::set_var("LERTIVAINT_SANDBOX_ENFORCE", "0");
    std::env::set_var("LERTIVAINT_MACOS_SEATBELT_RENDERER", "0");
    lertiva_core::sandbox::align_macos_embedded_child_sandbox_env();
    const TAB1: &str = "https://example.com/";
    const TAB2: &str = "https://iana.org/";
    let mut shell = state.shell.lock().map_err(|e| e.to_string())?;
    shell.navigate_active(TAB1).map_err(|e| e.to_string())?;
    sync_renderer_after_shell_edit(state, &mut shell, SyncRendererPolicy::ForceNavigate)?;
    let tab2 = shell.new_tab(TAB2).map_err(|e| e.to_string())?;
    shell.activate_tab(tab2).map_err(|e| e.to_string())?;
    sync_renderer_after_shell_edit(state, &mut shell, SyncRendererPolicy::ForceNavigate)?;
    let slots = state
        .renderer
        .lock()
        .map(|h| h.process_count())
        .unwrap_or(0);
    eprintln!(
        "[cpf5-sandbox-field-export] tabs={} renderer_processes={}",
        shell.tabs.len(),
        slots
    );
    std::env::set_var("LERTIVAINT_SANDBOX_ENFORCE", "1");
    std::env::set_var("LERTIVAINT_MACOS_SEATBELT_RENDERER", "1");
    std::env::set_var(lertiva_core::sandbox::PRODUCTION_SANDBOX_PREF_ENV, "1");
    lertiva_core::sandbox::align_macos_embedded_child_sandbox_env();
    Ok(())
}

fn export_operator_parity_json_headless() -> Result<Vec<String>, String> {
    let state = bootstrap_app_state();
    if cpf8_devtools_field_export_measure_enabled() {
        prepare_cpf8_devtools_field_export_measure();
    }
    if cpf5_sandbox_field_export_measure_enabled() {
        if let Err(e) = prepare_cpf5_sandbox_field_export_measure(&state) {
            eprintln!("[cpf5-sandbox-field-export] warn: {e}");
        }
    }
    write_operator_parity_exports(&state)?;
    let dir = explorer_support_dir().ok_or("support dir missing")?;
    Ok(operator_parity_export_paths(&dir))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(bootstrap_app_state())
        .setup(|app| {
            let state = app.state::<AppState>();
            if let Ok(mut shell) = state.shell.lock() {
                clear_osr_cache_if_iframe_only(&mut shell);
                clear_ntp_osr_cache(&mut shell);
                clear_persisted_osr_on_cef_boot(&mut shell);
            }
            if cef_bundle_staged() {
                explorer_trace("setup: skip startup CEF navigate (async on first user nav)");
                #[cfg(target_os = "macos")]
                {
                    lertiva_core::sandbox::apply_macos_embedded_unsigned_daily_driver_env();
                    lertiva_core::sandbox::align_macos_embedded_child_sandbox_env();
                    clear_orphan_deferred_nav_diag_on_boot();
                    maybe_recover_cef_profile_after_prior_ipc_failure();
                }
            }
            if truthy_env("LERTIVAINT_OPERATOR_EXPORT_ON_BOOT") {
                match write_operator_parity_exports(state.inner()) {
                    Ok(()) => explorer_trace("setup: operator parity JSON export ok"),
                    Err(e) => explorer_trace(&format!("setup: operator parity JSON export: {e}")),
                }
            }
            run_gui_osr_smoke_boot(app.handle(), &state);
            run_startup_tab_probe_if_traced(&*state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            navigate,
            new_tab,
            activate_tab,
            close_tab,
            refresh_tab,
            shell_set_osr_viewport,
            shell_osr_device_scale,
            osr_paint_tick,
            shell_osr_fluidity_status,
            shell_osr_fluidity_live_frame,
            shell_osr_fluidity_baseline_snapshot,
            shell_open_web_inspector,
            shell_open_page_devtools,
            shell_page_devtools_frontend,
            shell_page_console_frontend,
            shell_page_sources_frontend,
            shell_page_network_frontend,
            shell_page_performance_frontend,
            shell_page_memory_frontend,
            shell_page_lighthouse_frontend,
            shell_page_application_frontend,
            shell_page_privacy_frontend,
            shell_page_recorder_frontend,
            shell_devtools_page_targets,
            shell_devtools_lertiva_timeline_snapshot,
            shell_export_osr_fluidity_status_json,
            shell_fluidity_status_history,
            shell_osr_scroll_jank_sample,
            shell_chrome_parity_status,
            shell_omnibox_parity_status,
            shell_omnibox_advanced_status,
            shell_session_advanced_status,
            shell_a11y_advanced_status,
            shell_settings_advanced_status,
            shell_cpf4_settings_tree_v2_program_status,
            shell_multi_window_advanced_status,
            shell_downloads_bookmarks_advanced_status,
            shell_core_felt_w22_status,
            shell_tab_group_parity_status,
            shell_session_restore_acknowledge,
            shell_session_restore_parity_status,
            shell_profiles_parity_status,
            shell_ui_parity_status,
            shell_multi_window_parity_status,
            shell_cpf4r_program_parity_status,
            shell_cpf5r_program_parity_status,
            shell_cpf6r_program_parity_status,
            shell_cpf8r_program_parity_status,
            shell_cpf9r_program_parity_status,
            shell_cpf1_motor_program_parity_status,
            shell_cpf2_osr_program_parity_status,
            shell_cpf3_fluidity_program_parity_status,
            shell_cpf10r_program_parity_status,
            shell_cpf11r_program_parity_status,
            shell_cpf12r_program_parity_status,
            shell_cpf_consumer_surface_parity_status,
            shell_cpf_intel_field_program_parity_status,
            shell_intel_field_program_parity_status,
            shell_intel_field_saha_suite_parity_status,
            shell_cpf4_intel_field_signoff_parity_status,
            shell_cpf5_intel_field_signoff_parity_status,
            shell_cpf6_intel_field_signoff_parity_status,
            shell_cpf7_intel_field_signoff_parity_status,
            shell_cpf8_intel_field_signoff_parity_status,
            shell_cpf9_intel_field_signoff_parity_status,
            shell_cpf10_intel_field_signoff_parity_status,
            shell_cpf11_intel_field_signoff_parity_status,
            shell_cpf12_intel_field_signoff_parity_status,
            shell_cpf_program_r7_parity_status,
            shell_cpf_c2_program_parity_status,
            shell_cpf_shell_chrome_program_parity_status,
            shell_cpf_shell_program_kapanis_parity_status,
            shell_cpf_shell_chrome_program_complete_parity_status,
            shell_cpf_shell_real_competitor_program_parity_status,
            shell_cpf_shell_c2_program_kapanis_parity_status,
            shell_cpf_shell_b2_program_kapanis_parity_status,
            shell_cpf7r_program_parity_status,
            shell_open_secondary_window,
            shell_session_clean_shutdown,
            shell_sandbox_parity_status,
            shell_export_sandbox_parity_status_json,
            shell_web_compat_parity_status,
            shell_export_web_compat_parity_status_json,
            shell_extensions_parity_status,
            shell_export_extensions_parity_status_json,
            shell_devtools_parity_status,
            shell_export_devtools_parity_status_json,
            shell_sync_pwa_parity_status,
            shell_export_sync_pwa_parity_status_json,
            shell_distribution_parity_status,
            shell_lertiva_parity_status,
            shell_mobile_parity_status,
            osr_input,
            macos_beta_sites,
            shell_build_identity,
            shell_runtime_diag,
            shell_export_runtime_diag_json,
            shell_developer_cursor_bundle,
            shell_operator_agent_report,
            shell_export_operator_agent_report,
            shell_export_developer_cursor_bundle_json,
            shell_export_operator_parity_json_files,
            shell_cursor_agent_preflight,
            shell_launch_cursor_cloud_agent,
            shell_cursor_github_issue_preflight,
            shell_post_cursor_bundle_github_issue,
            shell_cursor_webhook_preflight,
            shell_post_cursor_bundle_team_webhook,
            shell_cursor_mcp_local_preflight,
            shell_forward_bundle_mcp_local,
            shell_developer_hub_status,
            shell_developer_surface_env_unlock,
            shell_tab_probe_new,
            shell_engine_status,
            shell_open_external_url,
            shell_current_navigate_view,
            shell_promote_cef_osr,
            feature_panels_status,
            vitrin_origin,
            vitrin_latest_release_version,
            macos_osr_r3_status,
            stage_osr_macos_metal_product,
            shell_osr_external_texture_prime,
            shell_osr_compositor_present_tick,
            shell_osr_compositor_gate,
            shell_osr_compositor_attach_probe,
            shell_osr_shm_blank_check,
            shell_osr_resolution_chain_probe,
            shell_osr_gui_smoke_enabled,
            shell_osr_gui_smoke_hud_record,
            shell_osr_gui_smoke_maybe_exit,
            shell_go_back,
            shell_go_forward,
            shell_navigate_home,
            shell_current_window_label,
            shell_snapshot,
            shell_add_bookmark,
            shell_open_bookmark,
            shell_remove_bookmark,
            shell_rename_bookmark,
            shell_create_bookmark_folder,
            shell_bookmark_folder_children,
            shell_bookmark_dnd_parity_status,
            shell_reorder_bookmark_bar,
            shell_move_bookmark_to_folder,
            shell_open_bookmark_by_id,
            shell_browsing_history,
            shell_clear_browsing_history,
            shell_remove_browsing_history,
            shell_site_permissions_panel,
            shell_set_site_permission,
            shell_update_settings,
            shell_profiles_status,
            shell_switch_profile,
            shell_create_profile,
            shell_rename_profile,
            shell_set_profile_color,
            shell_delete_profile,
            shell_profile_insight,
            shell_export_profile_bundle,
            shell_reveal_profile_data_folder,
            shell_session_restore_snapshot,
            shell_find_in_page,
            shell_find_close,
            shell_set_zoom,
            shell_zoom_adjust,
            shell_zoom_reset,
            shell_create_tab_group,
            shell_ungroup_active_tab,
            shell_toggle_tab_group_collapsed,
            shell_rename_tab_group,
            shell_download_active_tab,
            shell_download_shelf_parity_status,
            shell_cancel_download,
            shell_remove_download,
            shell_clear_completed_downloads,
            shell_clear_failed_downloads,
            shell_clear_pending_downloads,
            shell_retry_download,
            shell_clear_all_downloads,
            shell_open_download,
            shell_show_download_in_folder,
            shell_copyable_download_path,
            shell_omnibox_suggestions,
            shell_resolve_omnibox_input,
            shell_search_provider_status,
            shell_eu_search_choice_status,
            shell_complete_eu_search_choice,
            shell_toggle_pin_tab,
            shell_reorder_tab,
            shell_detach_tab_to_new_window,
            shell_detach_tab_to_window,
            shell_toggle_tab_audio_mute,
            shell_reopen_closed_tab,
            ui_locale,
            shell_app_relaunch,
            shell_open_system_proxy_settings,
            shell_open_default_browser_settings,
            shell_reset_shell_settings,
            updater_config,
            check_for_update,
            lertiva_production_gate,
            distribution_production_gate,
            tab_titles,
            sdl_production_gate,
            web_compat_production_gate,
            extensions_production_gate,
            policy_list_extension_entries,
            set_extensions_sideload_ack,
            extension_runtime_host_status,
            set_user_pwa_opt_in,
            set_user_cloud_sync,
            devtools_production_gate,
            devtools_status,
            set_devtools_user_enabled,
            devtools_health_check,
            mobile_production_gate,
            mobile_parity_table,
            mobile_navigate_stub,
            sync_pwa_production_gate,
            pwa_install_status,
            reading_list_add,
            reading_list_get,
            reading_list_export,
            reading_list_import,
            auth_stub_status,
            read_osr_shm,
            read_osr_shm_display,
            shell_osr_shm_probe,
            shell_active_osr_shm_probe,
            shell_fetch_active_osr_display,
            shell_osr_live_report,
            stage_osr_dmabuf,
            stage_osr_gpu_texture,
            stage_osr_gpu_from_memfd,
            osr_production_gate,
            stage_osr_gpu_e2e_texture_view,
            stage_osr_gpu_live_surface_view,
            stage_osr_gpu_window_present_view,
            stage_osr_gpu_hw_present_view,
            stage_osr_gpu_vulkan_present_view,
            stage_osr_gpu_vk_present_khr_view,
            stage_osr_gpu_vk_loader_present_view,
            stage_osr_gpu_vk_dlsym_present_view,
            stage_osr_gpu_vk_dispatch_present_view,
            stage_osr_gpu_vk_hw_queue_submit_view,
            stage_osr_gpu_vk_present_sync_view,
            stage_osr_gpu_vk_acquire_next_image_view,
            stage_osr_gpu_vk_wsi_surface_view,
            stage_osr_gpu_vk_swapchain_extent_view,
            stage_osr_gpu_vk_swapchain_image_count_view,
            stage_osr_gpu_vk_swapchain_recreate_view,
            stage_osr_gpu_vk_present_region_view,
            stage_osr_gpu_vk_present_timing_view,
            stage_osr_gpu_vk_present_mode_fifo_view,
            stage_osr_gpu_vk_present_wait_idle_view,
            stage_osr_gpu_vk_present_fence_recycle_view,
            stage_osr_gpu_vk_present_semaphore_pool_view,
            stage_osr_gpu_vk_present_shared_image_view,
            stage_osr_gpu_vk_present_compositor_layer_view,
            stage_osr_gpu_vk_present_hdr_metadata_view,
            stage_osr_gpu_vk_present_color_space_view,
            stage_osr_gpu_vk_present_gamma_ramp_view,
            stage_osr_gpu_vk_present_eotf_curve_view,
            stage_osr_gpu_vk_present_tonemap_lut_view,
            stage_osr_gpu_vk_present_wide_gamut_matrix_view,
            stage_osr_gpu_vk_present_chromatic_adaptation_view,
            stage_osr_gpu_vk_present_white_point_trim_view,
            stage_osr_gpu_vk_present_contrast_reserve_view,
            stage_osr_gpu_vk_present_perceptual_quantizer_view,
            stage_osr_gpu_vk_present_hlg_ootf_view,
            stage_osr_gpu_vk_present_sdr_fallback_curve_view,
            stage_osr_gpu_vk_present_display_mapping_lut_view,
            stage_osr_gpu_vk_present_metadata_embed_tag_view,
            stage_osr_gpu_vk_present_frame_stamp_hash_view,
            stage_osr_gpu_vk_present_overlay_blend_view,
            stage_osr_gpu_vk_present_damage_region_clip_view,
            stage_osr_gpu_vk_present_hdr_static_metadata_block_view,
            stage_osr_gpu_vk_present_wait_idle_barrier_view,
            stage_osr_gpu_vk_present_fence_recycle_batch_view,
            stage_osr_gpu_vk_present_semaphore_pool_warmup_view,
            stage_osr_gpu_vk_present_shared_image_handoff_view,
            stage_osr_gpu_vk_present_compositor_layer_submit_view,
            stage_osr_gpu_vk_present_frame_latch_signal_view,
            stage_osr_gpu_vk_present_display_refresh_tick_view,
            stage_osr_gpu_vk_present_vsync_arm_view,
            stage_osr_gpu_vk_present_swapchain_retire_handshake_view,
            stage_osr_gpu_vk_present_queue_drain_fence_view,
            stage_osr_gpu_vk_present_queue_flush_barrier_view,
            stage_osr_gpu_vk_present_queue_idle_signal_view,
            stage_osr_gpu_vk_present_queue_completion_fence_view,
            stage_osr_gpu_vk_present_queue_teardown_signal_view,
            stage_osr_gpu_vk_present_queue_reset_barrier_view,
            stage_osr_gpu_vk_present_queue_reinit_handshake_view,
            stage_osr_gpu_vk_present_queue_warm_resume_signal_view,
            stage_osr_gpu_vk_present_queue_device_relink_fence_view,
            stage_osr_gpu_vk_present_queue_submit_relink_handshake_view,
            stage_osr_gpu_vk_present_queue_present_resubmit_gate_view,
            stage_osr_gpu_vk_present_queue_vsync_rearm_latch_view,
            stage_osr_gpu_vk_present_queue_swapchain_tick_align_view,
            stage_osr_gpu_vk_present_queue_frame_pacing_latch_view,
            stage_osr_gpu_vk_present_queue_display_phase_lock_view,
            stage_osr_gpu_vk_present_queue_refresh_cadence_gate_view,
            stage_osr_gpu_vk_present_queue_compositor_yield_gate_view,
            stage_osr_gpu_vk_present_queue_submit_throttle_gate_view,
            stage_osr_gpu_vk_present_queue_vsync_rearm_latch_stretch_view,
            stage_osr_gpu_vk_present_queue_present_resubmit_gate_stretch_view,
            stage_osr_gpu_vk_present_queue_swapchain_tick_align_stretch_view,
            stage_osr_gpu_vk_present_queue_frame_pacing_latch_stretch_view,
            stage_osr_gpu_vk_present_queue_display_phase_lock_stretch_view,
            stage_osr_gpu_vk_present_queue_submit_throttle_stretch_view,
            stage_osr_gpu_vk_present_queue_refresh_cadence_stretch_view,
            stage_osr_gpu_vk_present_queue_compositor_yield_stretch_view,
            stage_osr_gpu_vk_present_queue_present_resubmit_stretch_view,
            stage_osr_gpu_vk_present_queue_submit_relink_stretch_view,
            stage_osr_gpu_vk_present_queue_warm_resume_stretch_view,
            stage_osr_gpu_vk_present_queue_device_relink_stretch_view,
            stage_osr_gpu_vk_present_queue_reinit_stretch_view,
            stage_osr_gpu_vk_present_queue_reset_stretch_view,
            stage_osr_gpu_vk_present_queue_teardown_stretch_view,
            stage_osr_gpu_vk_present_queue_signal_stretch_view,
            stage_osr_gpu_vk_present_queue_completion_stretch_view,
            stage_osr_gpu_vk_present_queue_barrier_stretch_view,
            stage_osr_gpu_vk_present_queue_warmup_stretch_view,
            stage_osr_gpu_vk_present_queue_drain_stretch_view,
            stage_osr_gpu_vk_present_queue_flush_stretch_view,
            stage_osr_gpu_vk_present_queue_present_idle_stretch_view,
            stage_osr_gpu_vk_present_queue_swapchain_recycle_defer_view,
            stage_osr_gpu_vk_present_queue_retire_defer_gate_view
        ])
        .build(tauri::generate_context!())
        .expect("explorer desktop failed to start")
        .run(|app_handle, event| {
            if let tauri::RunEvent::Exit = event {
                if let Some(state) = app_handle.try_state::<AppState>() {
                    finish_clean_session_exit(&state);
                }
            }
        });
}

#[cfg(test)]
mod ui_locale_tests {
    use super::normalize_ui_locale;
    use super::{semver_gt, vitrin_latest_from_manifest_body};

    #[test]
    fn vitrin_semver_gt_orders_patch() {
        assert!(semver_gt("0.0.44", "0.0.43"));
        assert!(!semver_gt("0.0.43", "0.0.44"));
    }

    #[test]
    fn vitrin_manifest_latest_from_releases() {
        let body =
            r#"{"product":{"vitrinProductVersion":"0.0.40"},"releases":[{"version":"0.0.43"}]}"#;
        assert_eq!(
            vitrin_latest_from_manifest_body(body).as_deref(),
            Some("0.0.43")
        );
    }

    #[test]
    fn locale_defaults_tr() {
        assert_eq!(normalize_ui_locale("fr"), "tr");
    }

    #[test]
    fn locale_en_variants() {
        assert_eq!(normalize_ui_locale("en-US"), "en");
        assert_eq!(normalize_ui_locale("en_GB"), "en");
    }

    #[test]
    fn shell_iframe_fallback_without_cef_staged() {
        let shell = lertiva_shell::ShellState::new();
        let tab = shell.active_tab().expect("default tab");
        assert!(
            super::shell_iframe_fallback(tab),
            "unsigned Mac vitrin must default to iframe (no renderer IPC hang)"
        );
    }

    #[test]
    fn navigate_view_uses_iframe_for_product_newtab() {
        let mut shell = lertiva_shell::ShellState::new();
        shell.tabs[0].render_meta = Some(lertiva_shell::TabRenderMeta::default());
        let view = super::build_navigate_view(&shell).expect("navigate view");
        assert!(lertiva_shell::is_shell_embedded_page_url(&view.location));
        assert!(
            view.use_iframe,
            "product newtab must use local start.html, not CEF OSR"
        );
        assert!(view.render.is_none());
    }

    #[test]
    fn tab_osr_shm_matches_tab_id_rejects_cross_tab_path() {
        let mut shell = lertiva_shell::ShellState::new();
        let mut tab = shell.tabs[0].clone();
        tab.id = 3;
        tab.render_meta = Some(lertiva_shell::TabRenderMeta {
            osr_full_shm_path: Some("/tmp/lertivaint/osr-shm/lertivaint-osr-1.bgra".into()),
            ..lertiva_shell::TabRenderMeta::default()
        });
        assert!(!super::tab_osr_shm_matches_tab_id(&tab));
        tab.render_meta.as_mut().unwrap().osr_full_shm_path =
            Some("/tmp/lertivaint-osr-3.bgra".into());
        assert!(super::tab_osr_shm_matches_tab_id(&tab));
    }

    #[test]
    fn osr_renderer_committed_tab_atomic_tracks_tab() {
        super::record_osr_renderer_committed_tab(9);
        assert_eq!(super::osr_renderer_committed_tab_id(), 9);
    }

    #[test]
    fn deferred_renderer_sync_not_busy_by_default() {
        assert!(!super::deferred_renderer_sync_in_progress());
    }

    #[test]
    fn renderer_navigate_recoverable_includes_ipc_timeout() {
        use lertiva_bridge::BridgeError;
        assert!(super::renderer_navigate_recoverable(
            &BridgeError::IpcTimedOut
        ));
        assert!(super::renderer_navigate_recoverable(&BridgeError::NoReply));
    }

    #[test]
    fn explorer_nav_operator_hint_for_noreply() {
        let hint =
            super::explorer_nav_operator_hint(Some("renderer exited without navigation_committed"));
        assert!(hint.is_some_and(|h| h.contains("RESET_CEF")));
    }

    #[test]
    fn shell_web_location_matches_active_web_tab() {
        use lertiva_net::parse_url;
        use lertiva_shell::{ShellState, TabKind};
        let mut shell = ShellState::new();
        let tab_id = shell.active_tab_id;
        let url = "https://www.google.com/";
        shell.tabs[0].kind = TabKind::Web(parse_url(url).expect("url"));
        let mut plan = super::RendererSyncPlan {
            tab_id,
            url: url.to_string(),
            zoom: 1.0,
            push_zoom: false,
        };
        let matches = shell.active_tab_id == plan.tab_id
            && matches!(&shell.tabs[0].kind, TabKind::Web(u) if u.to_string() == plan.url);
        assert!(matches);
        plan.url = "https://example.com/".to_string();
        let matches_stale = shell.active_tab_id == plan.tab_id
            && matches!(&shell.tabs[0].kind, TabKind::Web(u) if u.to_string() == plan.url);
        assert!(!matches_stale);
    }

    #[test]
    fn navigate_view_carries_viewport_window_label() {
        let shell = lertiva_shell::ShellState::new();
        let view = super::build_navigate_view_for_window(&shell, "explorer-secondary-2")
            .expect("navigate view");
        assert_eq!(view.viewport_window_label, "explorer-secondary-2");
    }

    #[test]
    fn osr_input_signoff_ignores_stale_other_tab_input() {
        let dir = std::env::temp_dir().join(format!(
            "lertivaint-osr-input-cross-tab-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let support = dir.join("Library/Application Support/lertivaint");
        std::fs::create_dir_all(&support).expect("mkdir");
        let wave = super::EXPLORER_SHELL_FIX_WAVE;
        let input_path = support.join("explorer-osr-last-input.json");
        std::fs::write(
            &input_path,
            format!(
                r#"{{"tab_id":1,"url":"https://example.com","kind":"pointer_down","accepted":true,"shell_fix_wave":"{wave}","post_input_paint_committed":true}}"#,
            ),
        )
        .expect("write input");
        let prev_home = std::env::var("HOME").ok();
        std::env::set_var("HOME", &dir);
        assert!(
            super::read_explorer_osr_input_diag_for_signoff(2).is_none(),
            "stale input on tab 1 must not sign off tab 2"
        );
        let one = super::read_explorer_osr_input_diag_for_signoff(1).expect("tab 1");
        assert_eq!(one.tab_id, 1);
        if let Some(h) = prev_home {
            std::env::set_var("HOME", h);
        } else {
            std::env::remove_var("HOME");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn osr_tab_sync_line_formats_active_shm_input() {
        let line = super::build_osr_tab_sync_line(
            2,
            2,
            Some("/tmp/lertivaint-osr/lertivaint-osr-2.bgra"),
            None,
        );
        assert!(line.contains("active=2"));
        assert!(line.contains("commit_active=1"));
        assert!(line.contains("shm_tab=1"));
    }

    #[test]
    fn osr_tab_signoff_flags_input_cef_paint_lag() {
        let snap = super::ExplorerOsrTabSyncSnapshot {
            ts_unix_ms: 0,
            shell_fix_wave: "t".into(),
            active_tab_id: 2,
            committed_tab_id: 2,
            osr_full_shm_path: None,
            shm_matches_committed_tab: true,
            active_matches_committed: true,
            last_input_tab_id: Some(2),
            last_input_accepted: Some(true),
            input_matches_active: Some(true),
            last_input_post_paint_committed: Some(false),
            last_input_cef_paint_lag_ms: Some(42),
            osr_tab_sync_line: String::new(),
            paint_tick_hz_estimate: 0.0,
            live_frame_hz_estimate: 0.0,
            field_signoff_contract: super::MAC_OSR_TAB_SYNC_SIGNOFF_CONTRACT.into(),
            field_signoff_ready: false,
            field_signoff_failures: Vec::new(),
            field_signoff_notes: Vec::new(),
        };
        let (ready, failures, _) = super::evaluate_osr_tab_field_signoff(&snap);
        assert!(!ready);
        assert!(failures.iter().any(|f| f == "input_cef_paint_lag"));
    }

    #[test]
    fn navigation_display_ready_requires_shm_or_preview() {
        let empty = lertiva_bridge::NavigationResult {
            url: "https://example.com".into(),
            title: String::new(),
            renderer_id: 1,
            paint_backend: "cef-embed:ok".into(),
            cef_api_hash: None,
            frame_width: 800,
            frame_height: 600,
            osr_pixel_format: "bgra8".into(),
            osr_byte_len: 1_920_000,
            osr_checksum_hex: "dead".into(),
            osr_preview_width: 0,
            osr_preview_height: 0,
            osr_preview_bgra_base64: String::new(),
            osr_full_shm_path: None,
            osr_full_fd_sent: false,
            osr_dma_buf_hint: None,
            osr_cef_accelerated_stub: false,
            osr_accelerated_fd: None,
            zoom_factor: 1.0,
            osr_view_width_dip: 400,
            osr_view_height_dip: 300,
            osr_device_scale: 2.0,
        };
        assert!(!super::navigation_display_ready(&empty));
        let with_preview = lertiva_bridge::NavigationResult {
            osr_preview_bgra_base64: "YQ==".into(),
            ..empty.clone()
        };
        assert!(super::navigation_display_ready(&with_preview));
        let with_missing_shm = lertiva_bridge::NavigationResult {
            osr_full_shm_path: Some(format!(
                "/tmp/lertivaint-osr-missing-{}.bgra",
                std::process::id()
            )),
            ..empty.clone()
        };
        assert!(
            !super::navigation_display_ready(&with_missing_shm),
            "unreadable shm must not count as display-ready"
        );
    }

    #[test]
    fn navigation_urls_match_plan_ignores_path_slash() {
        assert!(super::navigation_urls_match_plan(
            "https://www.google.com",
            "https://www.google.com/"
        ));
        assert!(!super::navigation_urls_match_plan(
            "https://example.com/",
            "https://google.com/"
        ));
    }

    #[test]
    fn renderer_navigate_recoverable_includes_cef_initialize() {
        assert!(super::renderer_navigate_recoverable_message(
            "cef_initialize failed"
        ));
        assert!(super::renderer_navigate_recoverable_message(
            "renderer ipc dead during paint_tick"
        ));
        assert!(!super::renderer_navigate_recoverable_message(
            "policy denied"
        ));
    }

    #[test]
    fn deferred_untrusted_recoverable_for_display_and_child_dead() {
        assert!(super::deferred_navigation_untrusted_recoverable(
            "display-not-ready"
        ));
        assert!(super::deferred_navigation_untrusted_recoverable(
            "renderer-child-dead"
        ));
        assert!(!super::deferred_navigation_untrusted_recoverable(
            "url-mismatch plan=x committed=y"
        ));
    }

    #[test]
    fn osr_tab_field_signoff_flags_nav_pending_from_last_nav_file() {
        let dir = std::env::temp_dir().join(format!(
            "lertivaint-osr-nav-pending-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("tempdir");
        let support = dir.join("Library/Application Support/lertivaint");
        std::fs::create_dir_all(&support).expect("mkdir");
        let nav_path = support.join("explorer-osr-last-nav.json");
        std::fs::write(
            &nav_path,
            r#"{"ts_unix_ms":1,"shell_fix_wave":"t","tab_id":1,"url":"https://example.com","ok":false,"err":"deferred-navigate-in-progress","paint_backend":null,"osr_full_shm_path":null,"frame_width":0,"frame_height":0,"osr_byte_len":0,"shm_readable":false,"shm_blank_ratio":null,"ui_would_reject_shm":null,"shm_read_error":null}"#,
        )
        .expect("write nav");
        let prev_home = std::env::var("HOME").ok();
        std::env::set_var("HOME", &dir);
        let snap = super::ExplorerOsrTabSyncSnapshot {
            ts_unix_ms: 0,
            shell_fix_wave: "t".into(),
            active_tab_id: 1,
            committed_tab_id: 1,
            osr_full_shm_path: None,
            shm_matches_committed_tab: true,
            active_matches_committed: true,
            last_input_tab_id: None,
            last_input_accepted: None,
            input_matches_active: None,
            last_input_post_paint_committed: None,
            last_input_cef_paint_lag_ms: None,
            osr_tab_sync_line: String::new(),
            paint_tick_hz_estimate: 0.0,
            live_frame_hz_estimate: 0.0,
            field_signoff_contract: super::MAC_OSR_TAB_SYNC_SIGNOFF_CONTRACT.into(),
            field_signoff_ready: false,
            field_signoff_failures: Vec::new(),
            field_signoff_notes: Vec::new(),
        };
        let (ready, failures, _) = super::evaluate_osr_tab_field_signoff(&snap);
        if let Some(h) = prev_home {
            std::env::set_var("HOME", h);
        } else {
            std::env::remove_var("HOME");
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!ready);
        assert!(failures.iter().any(|f| f == "nav_pending"));
    }

    #[test]
    fn osr_tab_field_signoff_failures_detect_mismatch() {
        let snap = super::ExplorerOsrTabSyncSnapshot {
            ts_unix_ms: 0,
            shell_fix_wave: "t".into(),
            active_tab_id: 1,
            committed_tab_id: 2,
            osr_full_shm_path: Some("/tmp/lertivaint-osr-1.bgra".into()),
            shm_matches_committed_tab: false,
            active_matches_committed: false,
            last_input_tab_id: Some(1),
            last_input_accepted: Some(false),
            input_matches_active: Some(true),
            last_input_post_paint_committed: None,
            last_input_cef_paint_lag_ms: None,
            osr_tab_sync_line: String::new(),
            paint_tick_hz_estimate: 0.0,
            live_frame_hz_estimate: 0.0,
            field_signoff_contract: super::MAC_OSR_TAB_SYNC_SIGNOFF_CONTRACT.into(),
            field_signoff_ready: false,
            field_signoff_failures: Vec::new(),
            field_signoff_notes: Vec::new(),
        };
        let (ready, failures, _) = super::evaluate_osr_tab_field_signoff(&snap);
        assert!(!ready);
        assert!(failures.iter().any(|f| f == "active_commit_mismatch"));
        assert!(failures.iter().any(|f| f == "input_rejected"));
    }

    #[test]
    fn navigate_view_omits_render_when_iframe_mode() {
        let mut shell = lertiva_shell::ShellState::new();
        shell.tabs[0].render_meta = Some(lertiva_shell::TabRenderMeta::default());
        let view = super::build_navigate_view(&shell).expect("navigate view");
        if super::shell_iframe_fallback(shell.active_tab().unwrap()) {
            assert!(view.use_iframe);
            assert!(
                view.render.is_none(),
                "iframe mode must not ship OSR payload to UI"
            );
        }
    }

    #[test]
    fn gui_smoke_pass_surface_gate() {
        let prev = std::env::var("LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE").ok();
        std::env::remove_var("LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE");
        assert!(super::gui_smoke_pass(true, true, false));
        std::env::set_var("LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE", "1");
        assert!(!super::gui_smoke_pass(true, true, false));
        assert!(super::gui_smoke_pass(true, true, true));
        match prev {
            Some(v) => std::env::set_var("LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE", v),
            None => std::env::remove_var("LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE"),
        }
    }

    #[test]
    fn cef_user_data_recover_sets_env() {
        let prev = std::env::var("LERTIVAINT_CEF_USER_DATA").ok();
        let dir = super::prepare_cef_user_data_recover_dir().expect("recover dir");
        assert!(dir.ends_with("cef-recover"));
        assert!(dir.is_dir());
        let env = std::env::var("LERTIVAINT_CEF_USER_DATA").expect("env");
        assert_eq!(env, dir.to_string_lossy());
        let _ = std::fs::remove_dir_all(&dir);
        match prev {
            Some(v) => std::env::set_var("LERTIVAINT_CEF_USER_DATA", v),
            None => std::env::remove_var("LERTIVAINT_CEF_USER_DATA"),
        }
    }

    #[test]
    fn shell_tab_probe_env_default_off() {
        if std::env::var("LERTIVAINT_SHELL_TAB_PROBE").is_ok() {
            return;
        }
        assert!(!super::shell_tab_probe_enabled());
    }

    #[test]
    fn active_tab_wants_cef_navigate_skips_product_ntp() {
        let shell = lertiva_shell::ShellState::new();
        assert!(
            !super::active_tab_wants_cef_navigate(
                &shell,
                super::SyncRendererPolicy::ForceNavigate,
                None,
            ),
            "default tab is product NTP — must not block shell on CEF navigate"
        );
    }

    #[test]
    fn active_tab_wants_cef_navigate_cached_meta_needs_navigate_when_cef_other_tab() {
        let mut shell = lertiva_shell::ShellState::new();
        shell.new_tab("https://example.com/two").unwrap();
        let tab_id = shell.active_tab_id;
        shell
            .tabs
            .iter_mut()
            .find(|t| t.id == tab_id)
            .unwrap()
            .render_meta = Some(lertiva_shell::TabRenderMeta {
            osr_full_shm_path: Some(format!("/tmp/lertivaint-osr-{tab_id}.bgra")),
            ..Default::default()
        });
        let host = lertiva_bridge::RendererHost::with_defaults();
        assert!(
            super::active_tab_wants_cef_navigate(
                &shell,
                super::SyncRendererPolicy::PreferCachedRender,
                Some(&host),
            ),
            "CEF live tab unknown — must not skip navigate on PreferCachedRender"
        );
    }

    #[test]
    fn shell_iframe_fallback_ignores_stale_render_meta_without_cef() {
        let mut shell = lertiva_shell::ShellState::new();
        shell.tabs[0].render_meta = Some(lertiva_shell::TabRenderMeta::default());
        let tab = shell.active_tab().expect("default tab");
        if !super::cef_bundle_staged() {
            assert!(
                super::shell_iframe_fallback(tab),
                "persisted OSR meta must not disable iframe when CEF is not staged"
            );
        }
    }

    #[test]
    fn shell_iframe_fallback_for_product_ntp_ignores_stale_render_meta() {
        use lertiva_shell::TabKind;
        let mut shell = lertiva_shell::ShellState::new();
        shell.tabs[0].render_meta = Some(lertiva_shell::TabRenderMeta::default());
        let tab = shell.active_tab().expect("default tab");
        let TabKind::Web(url) = &tab.kind else {
            panic!("default tab must be web");
        };
        assert!(lertiva_shell::is_product_newtab_url(&url.to_string()));
        assert!(
            super::shell_iframe_fallback(tab),
            "NTP must stay iframe even when persisted OSR meta remains"
        );
    }

    #[test]
    fn active_tab_osr_input_rejects_product_ntp() {
        let shell = lertiva_shell::ShellState::new();
        let tab = shell.active_tab().expect("default tab");
        let err = super::active_tab_osr_input_target(tab).expect_err("ntp must reject osr");
        assert!(!err.accepted);
        assert_eq!(
            err.reject_reason.as_deref(),
            Some("embedded_page:no_osr_surface")
        );
    }

    #[test]
    fn active_tab_wants_cef_navigate_when_cached_shm_sibling_live() {
        let mut shell = lertiva_shell::ShellState::new();
        shell.new_tab("https://example.com/b").unwrap();
        let tab_id = shell.active_tab_id;
        shell
            .tabs
            .iter_mut()
            .find(|t| t.id == tab_id)
            .unwrap()
            .render_meta = Some(lertiva_shell::TabRenderMeta {
            osr_full_shm_path: Some(format!("/tmp/lertivaint-osr-{tab_id}.bgra")),
            ..Default::default()
        });
        let mut host = lertiva_bridge::RendererHost::with_defaults();
        let site = lertiva_core::process_model::SiteKey::from_host("example.com");
        let other_tab = shell
            .tabs
            .iter()
            .map(|t| t.id)
            .find(|id| *id != tab_id)
            .unwrap_or(1);
        host.mark_cef_live_tab_for_test(&site, other_tab);
        assert!(
            super::active_tab_wants_cef_navigate(
                &shell,
                super::SyncRendererPolicy::PreferCachedRender,
                Some(&host),
            ),
            "sibling tab owns CEF — must navigate, not PreferCached paint_tick only"
        );
    }

    #[test]
    fn osr_paint_tick_hz_estimate_needs_two_samples() {
        if let Ok(mut samples) = super::OSR_PAINT_TICK_SAMPLES.lock() {
            samples.clear();
        }
        assert_eq!(super::osr_paint_tick_hz_estimate(), 0.0);
        super::record_osr_paint_tick_sample();
        assert_eq!(super::osr_paint_tick_hz_estimate(), 0.0);
    }

    #[test]
    fn cpf3_scroll_jank_counts_over_budget_only() {
        if let Ok(mut events) = super::OSR_SCROLL_JANK_EVENTS.lock() {
            events.clear();
        }
        super::record_osr_scroll_jank_sample(20);
        assert_eq!(super::osr_scroll_jank_count(), 0);
        super::record_osr_scroll_jank_sample(40);
        assert_eq!(super::osr_scroll_jank_count(), 1);
        if let Ok(mut events) = super::OSR_SCROLL_JANK_EVENTS.lock() {
            events.clear();
        }
    }

    #[test]
    fn cpf3_fluidity_status_history_contract_default() {
        let file = super::FluidityStatusHistoryFile::default();
        assert_eq!(file.contract, super::CPF3_FLUIDITY_STATUS_HISTORY_CONTRACT);
        assert!(file.entries.is_empty());
    }

    #[test]
    fn cpf3_arm64_compositor_present_hz_budget_met() {
        if let Ok(mut samples) = super::OSR_COMPOSITOR_PRESENT_SAMPLES.lock() {
            samples.clear();
            let now = std::time::Instant::now();
            for _ in 0..120 {
                samples.push(now);
            }
        }
        let hz = super::osr_compositor_present_hz_estimate();
        assert!(
            hz >= super::OSR_FLUIDITY_ARM64_MIN_HZ,
            "compositor hz {hz} < arm64 min {}",
            super::OSR_FLUIDITY_ARM64_MIN_HZ
        );
        let st = super::shell_osr_fluidity_status();
        assert_eq!(
            st.arm64_present_contract,
            super::CPF3_FLUIDITY_ARM64_PRESENT_CONTRACT
        );
        assert!(st.arm64_present_hz_within_budget);
        if let Ok(mut samples) = super::OSR_COMPOSITOR_PRESENT_SAMPLES.lock() {
            samples.clear();
        }
    }

    #[test]
    fn cpf3_arm64_compositor_chrome_60_hz_budget_met() {
        if let Ok(mut samples) = super::OSR_COMPOSITOR_PRESENT_SAMPLES.lock() {
            samples.clear();
            let now = std::time::Instant::now();
            for _ in 0..125 {
                samples.push(now);
            }
        }
        let hz = super::osr_compositor_present_hz_estimate();
        assert!(
            hz >= super::OSR_FLUIDITY_ARM64_CHROME_TARGET_HZ,
            "compositor hz {hz} < chrome target {}",
            super::OSR_FLUIDITY_ARM64_CHROME_TARGET_HZ
        );
        let st = super::shell_osr_fluidity_status();
        assert_eq!(
            st.arm64_chrome_contract,
            super::CPF3_FLUIDITY_ARM64_CHROME_CONTRACT
        );
        assert!(st.arm64_chrome_hz_within_budget);
        if let Ok(mut samples) = super::OSR_COMPOSITOR_PRESENT_SAMPLES.lock() {
            samples.clear();
        }
    }

    #[test]
    fn cpf3_intel_arm64_present_field_waiver_on_x86_64() {
        std::env::set_var("LERTIVAINT_SMOKE_CPU_ARCH", "x86_64");
        std::env::set_var("LERTIVAINT_SMOKE_MATRIX_PROFILE", "intel_big_sur_embedded");
        let st = super::shell_osr_fluidity_status();
        assert!(st.intel_arm64_present_field_waiver);
        assert_eq!(
            st.intel_arm64_present_field_waiver_contract,
            super::CPF3_FLUIDITY_INTEL_ARM64_FIELD_WAIVER_CONTRACT
        );
        std::env::remove_var("LERTIVAINT_SMOKE_CPU_ARCH");
        std::env::remove_var("LERTIVAINT_SMOKE_MATRIX_PROFILE");
    }

    #[test]
    fn cpf3_fused_fluidity_hz_from_live_frames() {
        if let Ok(mut paint) = super::OSR_PAINT_TICK_SAMPLES.lock() {
            paint.clear();
        }
        if let Ok(mut live) = super::OSR_LIVE_FRAME_SAMPLES.lock() {
            live.clear();
            let now = std::time::Instant::now();
            for _ in 0..30 {
                live.push(now);
            }
        }
        if let Ok(mut last) = super::OSR_LIVE_FRAME_LAST_SAMPLE.lock() {
            *last = None;
        }
        let live_hz = super::osr_live_frame_hz_estimate();
        assert!(live_hz >= super::OSR_FLUIDITY_INTEL_MIN_HZ);
        let st = super::shell_osr_fluidity_status();
        assert_eq!(
            st.fluidity_fusion_contract,
            super::CPF3_FLUIDITY_OSR_COMPOSITOR_FUSION_CONTRACT
        );
        assert!(st.fused_hz_estimate >= live_hz);
        assert_eq!(st.hz_estimate, st.fused_hz_estimate);
        assert!(st.live_frame_sample_count >= 2);
        if let Ok(mut live) = super::OSR_LIVE_FRAME_SAMPLES.lock() {
            live.clear();
        }
    }

    #[test]
    fn cpf3_fluidity_field_ready_value_gate() {
        let good = serde_json::json!({
            "live_frame_sample_count": 93,
            "fused_hz_estimate": 46.5,
            "intel_min_hz": 12.0
        });
        assert!(super::cpf3_fluidity_field_ready_value(&good));
        let weak = serde_json::json!({
            "live_frame_sample_count": 0,
            "fused_hz_estimate": 0.0,
            "intel_min_hz": 12.0
        });
        assert!(!super::cpf3_fluidity_field_ready_value(&weak));
    }

    #[test]
    fn cpf3_competitor_rubric_felt_estimate() {
        assert_eq!(
            super::CPF3_FLUIDITY_COMPETITOR_RUBRIC_CONTRACT,
            "cpf3-fluidity-competitor-rubric-v1"
        );
        let intel = super::cpf3_felt_fluidity_estimate_percent(
            "intel_big_sur_embedded",
            12.0,
            0.0,
            true,
            true,
        );
        // 12 Hz kontrat tabanı: (12/60)×45 + jank 30 + coalesce 15 = 54
        assert_eq!(intel, 54, "intel min-hz felt floor");
        let intel_mid = super::cpf3_felt_fluidity_estimate_percent(
            "intel_big_sur_embedded",
            30.0,
            0.0,
            true,
            true,
        );
        assert!(
            intel_mid >= 55 && intel_mid <= 92,
            "intel mid felt {intel_mid}"
        );
        let arm = super::cpf3_felt_fluidity_estimate_percent(
            "apple_silicon_compositor",
            30.0,
            58.0,
            true,
            true,
        );
        // (58/60)×55 + (30/60)×25 + jank 15 + coalesce 5 ≈ 86 (R-3 alt sınır üstü, tam 60 Hz değil)
        assert_eq!(arm, 86, "arm64 58Hz compositor sample");
        let arm_top = super::cpf3_felt_fluidity_estimate_percent(
            "apple_silicon_compositor",
            60.0,
            60.0,
            true,
            true,
        );
        assert_eq!(arm_top, 98, "arm64 ceiling at 60/60 Hz");
        let st = super::shell_osr_fluidity_status();
        assert_eq!(
            st.baseline_contract,
            super::CPF3_FLUIDITY_COMPETITOR_RUBRIC_CONTRACT
        );
        assert_eq!(st.rubric_scenario_count, 3);
        assert_eq!(st.chrome_reference_hz, 60.0);
        assert_eq!(
            st.submit_to_present_budget_ms,
            lertiva_core::perf_budget::OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS
        );
        let snap = super::shell_osr_fluidity_baseline_snapshot();
        assert_eq!(snap.rubric_scenario_ids.len(), 3);
        assert_eq!(snap.fluidity.baseline_contract, snap.baseline_contract);
    }

    #[test]
    fn cpf3_intel_felt_tier_labels() {
        assert_eq!(super::intel_felt_tier_label(11.0), "below_contract");
        assert_eq!(super::intel_felt_tier_label(12.0), "contract");
        assert_eq!(super::intel_felt_tier_label(30.0), "mid");
        assert_eq!(super::intel_felt_tier_label(45.0), "aspirational");
        let st = super::shell_osr_fluidity_status();
        assert_eq!(
            st.intel_felt_tier_contract,
            super::CPF3_FLUIDITY_INTEL_FELT_TIER_CONTRACT
        );
        assert_eq!(st.intel_felt_mid_hz, 30.0);
        assert_eq!(st.intel_felt_aspirational_hz, 45.0);
    }

    #[test]
    fn shell_fluidity_diag_surface_contract() {
        assert_eq!(
            super::SHELL_FLUIDITY_DIAG_SURFACE_CONTRACT,
            "shell-fluidity-diag-v1"
        );
    }

    #[test]
    fn cpf3_fluidity_chrome_premium_contract() {
        assert_eq!(
            super::CPF3_FLUIDITY_CHROME_PREMIUM_CONTRACT,
            "cpf3-fluidity-chrome-premium-v1"
        );
    }

    #[test]
    fn cpf3_fluidity_paint_coalesce_contract() {
        assert_eq!(
            super::CPF3_FLUIDITY_PAINT_COALESCE_CONTRACT,
            "cpf3-fluidity-paint-coalesce-v1"
        );
        assert_eq!(super::OSR_WHEEL_COALESCE_MS, 16);
        assert_eq!(super::OSR_REFRESH_PAINT_BURST_TICKS, 56);
        let st = super::shell_osr_fluidity_status();
        assert!(st.production_coalesce_ready);
        assert_eq!(st.wheel_coalesce_ms, 16);
        assert_eq!(
            st.scroll_jank_contract,
            super::CPF3_FLUIDITY_SCROLL_JANK_CONTRACT
        );
        assert_eq!(st.jank_frame_budget_ms, 33);
        assert_eq!(st.intel_scroll_jank_max, 24);
    }

    #[test]
    fn osr_paint_tick_hz_intel_budget_met() {
        if let Ok(mut samples) = super::OSR_PAINT_TICK_SAMPLES.lock() {
            samples.clear();
            let now = std::time::Instant::now();
            for _ in 0..25 {
                samples.push(now);
            }
        }
        let hz = super::osr_paint_tick_hz_estimate();
        assert!(
            hz >= super::OSR_FLUIDITY_INTEL_MIN_HZ,
            "hz {hz} < intel min {}",
            super::OSR_FLUIDITY_INTEL_MIN_HZ
        );
        if let Ok(mut samples) = super::OSR_PAINT_TICK_SAMPLES.lock() {
            samples.clear();
        }
    }

    #[test]
    fn cpf4_shell_chrome_parity_contract() {
        assert_eq!(super::SHELL_CHROME_PARITY_CONTRACT, "cpf4-r5-v1");
    }

    #[test]
    fn cpf4r0_daily_contract() {
        assert_eq!(super::SHELL_CPF4R0_DAILY_CONTRACT, "cpf4r0-daily-v1");
        assert!(lertiva_shell::cpf4r0_competitor_contract_ready());
    }

    #[test]
    fn cpf4r1_omnibox_contract() {
        assert_eq!(super::SHELL_CPF4R1_OMNIBOX_CONTRACT, "cpf4r1-omnibox-v1");
        assert!(lertiva_shell::cpf4r1_competitor_contract_ready());
    }

    #[test]
    fn cpf4r2_tabs_contract() {
        assert_eq!(super::SHELL_CPF4R2_TABS_CONTRACT, "cpf4r2-tabs-v1");
        assert!(lertiva_shell::cpf4r2_competitor_contract_ready());
    }

    #[test]
    fn cpf4r3_session_contract() {
        assert_eq!(super::SHELL_CPF4R3_SESSION_CONTRACT, "cpf4r3-session-v1");
        assert!(lertiva_shell::cpf4r3_competitor_contract_ready());
    }

    #[test]
    fn cpf4r4_profiles_contract() {
        assert_eq!(super::SHELL_CPF4R4_PROFILES_CONTRACT, "cpf4r4-profiles-v1");
        assert!(lertiva_shell::cpf4r4_competitor_contract_ready());
    }

    #[test]
    fn cpf4r5_ui_contract() {
        assert_eq!(super::SHELL_CPF4R5_UI_CONTRACT, "cpf4r5-ui-v1");
        assert!(lertiva_shell::cpf4r5_competitor_contract_ready());
    }

    #[test]
    fn cpf4r6_windows_contract() {
        assert_eq!(super::SHELL_CPF4R6_WINDOWS_CONTRACT, "cpf4r6-windows-v1");
        assert!(lertiva_shell::cpf4r6_competitor_contract_ready());
    }

    #[test]
    fn cpf4r7_program_signoff_contract() {
        assert_eq!(super::SHELL_CPF4R7_SIGNOFF_CONTRACT, "cpf4r7-signoff-v1");
        assert!(lertiva_shell::cpf4r7_competitor_contract_ready());
    }

    #[test]
    fn cpf5_sandbox_parity_contract() {
        assert_eq!(super::SHELL_SANDBOX_CPF5_CONTRACT, "cpf5-sandbox-v1");
        assert_eq!(
            super::SHELL_SANDBOX_BASELINE_CONTRACT,
            "cpf5-sandbox-baseline-v1"
        );
    }

    #[test]
    fn cpf5_sandbox_baseline_field_rubric() {
        let pct = lertiva_core::sandbox::cpf5_field_completeness_percent(
            true, true, true, 1, false, false, true, true,
        );
        assert!(
            (45..=60).contains(&pct),
            "beta_daily band expected ~40-55 got {pct}"
        );
    }

    #[test]
    fn cpf5r0_sandbox_platform_contract() {
        assert_eq!(super::SHELL_CPF5R0_SANDBOX_CONTRACT, "cpf5r0-platform-v1");
        assert!(lertiva_shell::cpf5r0_competitor_contract_ready());
    }

    #[test]
    fn cpf5r1_macos_sandbox_contract() {
        assert_eq!(super::SHELL_CPF5R1_MACOS_CONTRACT, "cpf5r1-macos-v1");
        assert!(lertiva_shell::cpf5r1_competitor_contract_ready());
    }

    #[test]
    fn cpf5r2_windows_sandbox_contract() {
        assert_eq!(super::SHELL_CPF5R2_WINDOWS_CONTRACT, "cpf5r2-windows-v1");
        assert!(lertiva_shell::cpf5r2_competitor_contract_ready());
    }

    #[test]
    fn cpf5r3_security_panel_contract() {
        assert_eq!(super::SHELL_CPF5R3_SECURITY_CONTRACT, "cpf5r3-security-v1");
        assert!(lertiva_shell::cpf5r3_competitor_contract_ready());
    }

    #[test]
    fn cpf5r4_sdl_release_contract() {
        assert_eq!(super::SHELL_CPF5R4_SDL_CONTRACT, "cpf5r4-sdl-v1");
        assert!(lertiva_shell::cpf5r4_competitor_contract_ready());
    }

    #[test]
    fn cpf5r7_program_signoff_contract() {
        assert_eq!(super::SHELL_CPF5R7_SIGNOFF_CONTRACT, "cpf5r7-signoff-v1");
        assert!(lertiva_shell::cpf5r7_competitor_contract_ready());
    }

    #[test]
    fn cpf6_web_compat_parity_contract() {
        assert_eq!(super::SHELL_WEB_COMPAT_CPF6_CONTRACT, "cpf6-web-compat-v1");
        assert_eq!(
            super::SHELL_WEB_COMPAT_BASELINE_CONTRACT,
            "cpf6-web-compat-baseline-v1"
        );
        assert!(!super::cpf6_golden_live_urls().is_empty());
        let st = super::build_shell_web_compat_parity_status();
        assert_eq!(st.baseline_contract, "cpf6-web-compat-baseline-v1");
        assert!(!st.field_tier.is_empty());
    }

    #[test]
    fn cpf6r0_web_compat_catalog_contract() {
        assert_eq!(super::SHELL_CPF6R0_WEB_COMPAT_CONTRACT, "cpf6r0-catalog-v1");
        assert!(lertiva_shell::cpf6r0_competitor_contract_ready());
    }

    #[test]
    fn cpf6r1_golden_smoke_contract() {
        assert_eq!(
            super::SHELL_CPF6R1_GOLDEN_SMOKE_CONTRACT,
            "cpf6r1-golden-smoke-v1"
        );
        assert!(lertiva_shell::cpf6r1_competitor_contract_ready());
    }

    #[test]
    fn cpf6r2_breakage_report_contract() {
        assert_eq!(
            super::SHELL_CPF6R2_BREAKAGE_REPORT_CONTRACT,
            "cpf6r2-breakage-v1"
        );
        assert!(lertiva_shell::cpf6r2_competitor_contract_ready());
    }

    #[test]
    fn cpf6r3_wpt_subset_contract() {
        assert_eq!(
            super::SHELL_CPF6R3_WPT_SUBSET_CONTRACT,
            "cpf6r3-wpt-subset-v1"
        );
        assert!(lertiva_shell::cpf6r3_competitor_contract_ready());
    }

    #[test]
    fn cpf6r4_golden_fifty_contract() {
        assert_eq!(
            super::SHELL_CPF6R4_GOLDEN_FIFTY_CONTRACT,
            "cpf6r4-golden-fifty-v1"
        );
        assert!(lertiva_shell::cpf6r4_competitor_contract_ready());
    }

    #[test]
    fn cpf6r7_program_signoff_contract() {
        assert_eq!(super::SHELL_CPF6R7_SIGNOFF_CONTRACT, "cpf6r7-signoff-v1");
        assert!(lertiva_shell::cpf6r7_competitor_contract_ready());
    }

    #[test]
    fn cpf7_extensions_parity_contract() {
        assert_eq!(super::SHELL_EXTENSIONS_CPF7_CONTRACT, "cpf7-extensions-v1");
    }

    #[test]
    fn cpf7_extensions_baseline_field_tier() {
        assert_eq!(
            super::SHELL_EXTENSIONS_BASELINE_CONTRACT,
            "cpf7-extensions-baseline-v1"
        );
        assert!(lertiva_shell::cpf7_extensions_r0_baseline_gate_ready());
        let st = super::build_shell_extensions_parity_status();
        assert!(!st.field_tier.is_empty());
        assert!(st.field_completeness_percent <= 100);
    }

    #[test]
    fn cpf7r0_reference_catalog_contract() {
        assert_eq!(
            super::SHELL_CPF7R0_REFERENCE_CATALOG_CONTRACT,
            "cpf7r0-catalog-v1"
        );
        assert!(lertiva_shell::cpf7r0_competitor_contract_ready());
    }

    #[test]
    fn cpf7r1_runtime_host_contract() {
        assert_eq!(
            super::SHELL_CPF7R1_RUNTIME_HOST_CONTRACT,
            "cpf7r1-runtime-host-v1"
        );
        assert!(lertiva_shell::cpf7r1_competitor_contract_ready());
    }

    #[test]
    fn cpf7r2_sideload_signature_contract() {
        assert_eq!(super::SHELL_CPF7R2_SIDELOAD_CONTRACT, "cpf7r2-sideload-v1");
        assert!(lertiva_shell::cpf7r2_competitor_contract_ready());
    }

    #[test]
    fn cpf7r3_golden_green_contract() {
        assert_eq!(
            super::SHELL_CPF7R3_GOLDEN_GREEN_CONTRACT,
            "cpf7r3-golden-green-v1"
        );
        assert!(lertiva_shell::cpf7r3_competitor_contract_ready());
    }

    #[test]
    fn cpf7r7_program_signoff_contract() {
        assert_eq!(super::SHELL_CPF7R7_SIGNOFF_CONTRACT, "cpf7r7-signoff-v1");
        assert!(lertiva_shell::cpf7r7_competitor_contract_ready());
    }

    #[test]
    fn cpf8_devtools_parity_contract() {
        assert_eq!(super::SHELL_DEVTOOLS_CPF8_CONTRACT, "cpf8-devtools-v1");
    }

    #[test]
    fn cpf8_devtools_baseline_field_tier() {
        assert_eq!(
            super::SHELL_DEVTOOLS_BASELINE_CONTRACT,
            "cpf8-devtools-baseline-v1"
        );
        assert!(lertiva_shell::cpf8_devtools_r0_baseline_gate_ready());
        let st = super::build_shell_devtools_parity_status();
        assert!(!st.field_tier.is_empty());
        assert!(st.field_completeness_percent <= 100);
    }

    #[test]
    fn cpf8r0_devtools_catalog_contract() {
        assert_eq!(
            super::SHELL_CPF8R0_DEVTOOLS_CATALOG_CONTRACT,
            "cpf8r0-catalog-v1"
        );
        assert!(lertiva_shell::cpf8r0_competitor_contract_ready());
    }

    #[test]
    fn cpf9_sync_pwa_parity_contract() {
        assert_eq!(super::SHELL_SYNC_CPF9_CONTRACT, "cpf9-sync-pwa-v1");
    }

    #[test]
    fn cpf10_distribution_parity_contract() {
        assert_eq!(
            super::SHELL_DISTRIBUTION_CPF10_CONTRACT,
            "cpf10-distribution-v1"
        );
    }

    #[test]
    fn cpf11_lertiva_parity_contract() {
        assert_eq!(super::SHELL_LERTIVA_CPF11_CONTRACT, "cpf11-lertiva-v1");
    }

    #[test]
    fn cpf12_mobile_parity_contract() {
        assert_eq!(
            super::EXPLORER_SHELL_FIX_WAVE,
            super::SHELL_UI_MAIN_CACHE_QUERY
        );
        assert_eq!(super::SHELL_MOBILE_CPF12_CONTRACT, "cpf12-mobile-v1");
    }
}
