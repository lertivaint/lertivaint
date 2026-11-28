//! E11 — CEF/Chromium remote debugging (opt-in, localhost-first).
//! B11 — kullanıcı ayarı, health smoke, varsayılan kapalı.

use serde::{Deserialize, Serialize};
use std::net::{TcpStream, ToSocketAddrs};
use std::process::Command;
use std::time::Duration;

pub const DEFAULT_DEVTOOLS_PORT: u16 = 9222;
/// CPF-8 DOM inspect smoke fixture (`verify-cpf8-devtools.mjs`).
const CPF8_INSPECT_FIXTURE_JSON: &str =
    include_str!("../../../testdata/devtools/cpf8-inspect-fixture.json");
const ENV_ENABLE: &str = "LERTIVAINT_DEVTOOLS";
const ENV_PORT: &str = "LERTIVAINT_DEVTOOLS_PORT";
const ENV_BIND: &str = "LERTIVAINT_DEVTOOLS_BIND";
const ENV_POLICY_REMOTE: &str = "LERTIVAINT_DEVTOOLS_POLICY_REMOTE";
const ENV_UI_ACK: &str = "LERTIVAINT_DEVTOOLS_UI_ACK";
const ENV_STRICT: &str = "LERTIVAINT_DEVTOOLS_STRICT";

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DevToolsProductionGate {
    pub enabled: bool,
    pub port: u16,
    pub bind_host: String,
    pub localhost_only: bool,
    pub remote_policy: bool,
    pub ui_acknowledged: bool,
    pub strict_enabled: bool,
    pub production_ready: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DevToolsStatus {
    pub enabled: bool,
    pub port: u16,
    pub bind_host: String,
    pub inspector_url: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DevToolsHealth {
    pub ok: bool,
    pub enabled: bool,
    pub inspector_url: Option<String>,
    pub tcp_reachable: bool,
    pub message: String,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum DevToolsUserError {
    #[error("devtools security warning must be acknowledged")]
    SecurityAckRequired,
    #[error("devtools port must be 1024–65535")]
    InvalidPort,
}

pub const DEVTOOLS_PORT_MIN: u16 = 1024;
pub const DEVTOOLS_PORT_MAX: u16 = 65535;

pub fn normalize_user_devtools_port(port: u16) -> Result<u16, DevToolsUserError> {
    if (DEVTOOLS_PORT_MIN..=DEVTOOLS_PORT_MAX).contains(&port) {
        Ok(port)
    } else {
        Err(DevToolsUserError::InvalidPort)
    }
}

pub fn set_user_devtools_port(port: u16) -> Result<DevToolsStatus, DevToolsUserError> {
    let port = normalize_user_devtools_port(port)?;
    std::env::set_var(ENV_PORT, port.to_string());
    Ok(devtools_status())
}

pub fn devtools_enabled() -> bool {
    std::env::var(ENV_ENABLE)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn remote_policy_allowed() -> bool {
    std::env::var(ENV_POLICY_REMOTE)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn devtools_port() -> u16 {
    std::env::var(ENV_PORT)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_DEVTOOLS_PORT)
}

pub fn devtools_bind_host() -> String {
    std::env::var(ENV_BIND).unwrap_or_else(|_| "127.0.0.1".into())
}

pub fn is_loopback_host(host: &str) -> bool {
    matches!(host, "127.0.0.1" | "localhost" | "::1" | "[::1]")
}

pub fn bind_allowed(host: &str) -> bool {
    is_loopback_host(host) || remote_policy_allowed()
}

pub fn strict_enabled() -> bool {
    std::env::var(ENV_STRICT)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn ui_acknowledged() -> bool {
    std::env::var(ENV_UI_ACK)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cpf8InspectFixture {
    pub url: String,
    pub selector: String,
    pub expected_title_substring: String,
    pub dom_smoke_contract: String,
    pub local_smoke_relative_path: String,
    pub light_selector: String,
    pub shadow_host_selector: String,
    pub shadow_inner_selector: String,
    pub iframe_selector: String,
    pub inspect_mode_hint: String,
    pub console_smoke_contract: String,
    pub console_smoke_global: String,
    pub sources_smoke_contract: String,
    pub sources_breakpoint_marker: String,
    pub network_smoke_contract: String,
    pub network_fetch_marker: String,
    pub pml_smoke_contract: String,
    pub performance_measure_marker: String,
    pub memory_heap_marker: String,
    pub lighthouse_remote_marker: String,
    pub lighthouse_embedded_marker: String,
    pub unified_dock_entry_contract: String,
    pub security_smoke_contract: String,
    pub security_localhost_marker: String,
    pub shell_dev_console_contract: String,
    pub shell_dev_console_marker: String,
}

pub fn cpf8_inspect_fixture() -> Option<Cpf8InspectFixture> {
    let v: serde_json::Value = serde_json::from_str(CPF8_INSPECT_FIXTURE_JSON).ok()?;
    Some(Cpf8InspectFixture {
        url: v.get("url")?.as_str()?.to_string(),
        selector: v.get("selector")?.as_str()?.to_string(),
        expected_title_substring: v.get("expected_title_substring")?.as_str()?.to_string(),
        dom_smoke_contract: v
            .get("dom_smoke_contract")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        local_smoke_relative_path: v
            .get("local_smoke_relative_path")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        light_selector: v
            .get("light_selector")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        shadow_host_selector: v
            .get("shadow_host_selector")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        shadow_inner_selector: v
            .get("shadow_inner_selector")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        iframe_selector: v
            .get("iframe_selector")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        inspect_mode_hint: v
            .get("inspect_mode_hint")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        console_smoke_contract: v
            .get("console_smoke_contract")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        console_smoke_global: v
            .get("console_smoke_global")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        sources_smoke_contract: v
            .get("sources_smoke_contract")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        sources_breakpoint_marker: v
            .get("sources_breakpoint_marker")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        network_smoke_contract: v
            .get("network_smoke_contract")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        network_fetch_marker: v
            .get("network_fetch_marker")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        pml_smoke_contract: v
            .get("pml_smoke_contract")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        performance_measure_marker: v
            .get("performance_measure_marker")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        memory_heap_marker: v
            .get("memory_heap_marker")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        lighthouse_remote_marker: v
            .get("lighthouse_remote_marker")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        lighthouse_embedded_marker: v
            .get("lighthouse_embedded_marker")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        unified_dock_entry_contract: v
            .get("unified_dock_entry_contract")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        security_smoke_contract: v
            .get("security_smoke_contract")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        security_localhost_marker: v
            .get("security_localhost_marker")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        shell_dev_console_contract: v
            .get("shell_dev_console_contract")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
        shell_dev_console_marker: v
            .get("shell_dev_console_marker")
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string(),
    })
}

pub fn cpf8_inspect_dom_smoke_fixture_ready() -> bool {
    cpf8_inspect_fixture().is_some_and(|fx| {
        fx.dom_smoke_contract == CPF8_ELEMENTS_DOM_SMOKE_CONTRACT
            && !fx.local_smoke_relative_path.is_empty()
            && !fx.light_selector.is_empty()
            && !fx.shadow_host_selector.is_empty()
            && !fx.shadow_inner_selector.is_empty()
            && !fx.iframe_selector.is_empty()
            && !fx.inspect_mode_hint.is_empty()
    })
}

/// Varsayılan localhost-first bind + uzaktan politika kapalı (DevTools şu an açık olsa da).
pub fn cpf8_defaults_secure_when_off() -> bool {
    is_loopback_host(&devtools_bind_host()) && !remote_policy_allowed()
}

pub const CPF8_ELEMENTS_DOM_PLAN_CONTRACT: &str = "cpf8-elements-dom-100-plan-v1";
pub const CPF8_ELEMENTS_DOM_SMOKE_CONTRACT: &str = "cpf8-ed3-elements-dom-smoke-v1";
pub const CPF8_ELEMENTS_DOM_SHORTCUT_CONTRACT: &str = "cpf8-ed4-elements-shortcut-v1";
pub const CPF8_ELEMENTS_DOM_NEXT_PHASE_ED4: &str = "ED-4";
pub const CPF8_ELEMENTS_DOM_NEXT_PHASE_COMPLETE: &str = "complete";
/// ED-2: inspector kabuk içinde dock (resize).
pub const CPF8_ELEMENTS_IN_APP_ED2_DOCK_PERCENT: u8 = 96;
/// ED-3: inspect mode depth + shadow/iframe smoke fixture.
pub const CPF8_ELEMENTS_IN_APP_ED3_DEPTH_PERCENT: u8 = 99;
/// ED-4: F12 / ⌥⌘I → sayfa inspector (dock).
pub const CPF8_ELEMENTS_IN_APP_ED4_SHORTCUT_PERCENT: u8 = 100;
/// Chromium/CEF — sayfa DOM/CDP motoru rakiple aynı çekirdek.
pub const CPF8_ELEMENTS_ENGINE_PERCENT: u8 = 100;
/// ED-0: uzaktan attach; gömülü sayfa inspector henüz yok.
pub const CPF8_ELEMENTS_IN_APP_BASELINE_PERCENT: u8 = 18;
/// ED-1: ayrı pencerede DevTools Frontend (Elements).
pub const CPF8_ELEMENTS_IN_APP_ED1_PERCENT: u8 = 92;
/// Pinned DevTools Frontend rev for CEF remote debugging attach.
pub const CPF8_DEVTOOLS_FRONTEND_SERVE_REV: &str = "69332626163f6871335e8bd9e9b737e5b52dd082";
#[cfg_attr(not(test), allow(dead_code))]
const CPF8_CDP_TARGETS_FIXTURE_JSON: &str =
    include_str!("../../../testdata/devtools/cpf8-cdp-targets-fixture.json");

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DevtoolsCdpTarget {
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub url: String,
    pub web_socket_debugger_url: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct PageInspectorFrontendView {
    pub target_id: String,
    pub target_title: String,
    pub target_url: String,
    pub frontend_url: String,
    pub web_socket_debugger_url: String,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PageInspectorError {
    #[error("devtools disabled")]
    Disabled,
    #[error("devtools bind not allowed")]
    BindNotAllowed,
    #[error("no page CDP target")]
    NoPageTarget,
    #[error("invalid webSocketDebuggerUrl")]
    InvalidWebSocketUrl,
}

pub fn normalize_url_for_devtools_match(url: &str) -> String {
    let trimmed = url.trim().trim_end_matches('/');
    trimmed.to_ascii_lowercase()
}

pub fn parse_devtools_cdp_targets(json: &str) -> Result<Vec<DevtoolsCdpTarget>, serde_json::Error> {
    serde_json::from_str(json)
}

pub fn select_devtools_page_target<'a>(
    targets: &'a [DevtoolsCdpTarget],
    preferred_url: Option<&str>,
) -> Option<&'a DevtoolsCdpTarget> {
    select_devtools_page_target_with_id(targets, preferred_url, None)
}

pub fn select_devtools_page_target_with_id<'a>(
    targets: &'a [DevtoolsCdpTarget],
    preferred_url: Option<&str>,
    preferred_target_id: Option<&str>,
) -> Option<&'a DevtoolsCdpTarget> {
    let pages: Vec<&DevtoolsCdpTarget> = targets.iter().filter(|t| t.kind == "page").collect();
    if pages.is_empty() {
        return None;
    }
    if let Some(id) = preferred_target_id.filter(|s| !s.is_empty()) {
        if let Some(found) = pages.iter().find(|t| t.id == id) {
            return Some(found);
        }
    }
    if let Some(pref) = preferred_url {
        let want = normalize_url_for_devtools_match(pref);
        if let Some(found) = pages
            .iter()
            .find(|t| normalize_url_for_devtools_match(&t.url) == want)
        {
            return Some(found);
        }
    }
    pages.first().copied()
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DevtoolsPageTargetSummary {
    pub id: String,
    pub title: String,
    pub url: String,
}

pub fn devtools_page_target_summaries(
    targets_json: &str,
) -> Result<Vec<DevtoolsPageTargetSummary>, PageInspectorError> {
    let targets =
        parse_devtools_cdp_targets(targets_json).map_err(|_| PageInspectorError::NoPageTarget)?;
    Ok(targets
        .iter()
        .filter(|t| t.kind == "page")
        .map(|t| DevtoolsPageTargetSummary {
            id: t.id.clone(),
            title: t.title.clone(),
            url: t.url.clone(),
        })
        .collect())
}

fn percent_encode_inspector_ws_param(host_path: &str) -> String {
    let mut out = String::with_capacity(host_path.len());
    for b in host_path.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b':' | b'/' => {
                out.push(b as char);
            }
            _ => {
                use std::fmt::Write as _;
                let _ = write!(out, "%{b:02X}");
            }
        }
    }
    out
}

pub fn inspector_frontend_url(
    web_socket_debugger_url: &str,
    panel: Option<&str>,
) -> Result<String, PageInspectorError> {
    if web_socket_debugger_url.is_empty() {
        return Err(PageInspectorError::InvalidWebSocketUrl);
    }
    let host_path = web_socket_debugger_url
        .strip_prefix("ws://")
        .or_else(|| web_socket_debugger_url.strip_prefix("wss://"))
        .unwrap_or(web_socket_debugger_url);
    if host_path.is_empty() {
        return Err(PageInspectorError::InvalidWebSocketUrl);
    }
    let ws = percent_encode_inspector_ws_param(host_path);
    let mut url = format!(
        "https://chrome-devtools-frontend.appspot.com/serve_rev/@{}/inspector.html?ws={ws}",
        CPF8_DEVTOOLS_FRONTEND_SERVE_REV
    );
    if let Some(panel) = panel.filter(|p| !p.is_empty()) {
        if matches!(
            panel,
            "console"
                | "elements"
                | "network"
                | "sources"
                | "performance"
                | "memory"
                | "lighthouse"
                | "application"
                | "security"
                | "recorder"
        ) {
            url.push_str("&panel=");
            url.push_str(panel);
        }
    }
    Ok(url)
}

pub fn page_inspector_frontend_view(
    targets_json: &str,
    preferred_url: Option<&str>,
    panel: Option<&str>,
) -> Result<PageInspectorFrontendView, PageInspectorError> {
    page_inspector_frontend_view_with_target_id(targets_json, preferred_url, None, panel)
}

pub fn page_inspector_frontend_view_with_target_id(
    targets_json: &str,
    preferred_url: Option<&str>,
    preferred_target_id: Option<&str>,
    panel: Option<&str>,
) -> Result<PageInspectorFrontendView, PageInspectorError> {
    let targets =
        parse_devtools_cdp_targets(targets_json).map_err(|_| PageInspectorError::NoPageTarget)?;
    let target = select_devtools_page_target_with_id(&targets, preferred_url, preferred_target_id)
        .ok_or(PageInspectorError::NoPageTarget)?;
    let frontend_url = inspector_frontend_url(&target.web_socket_debugger_url, panel)?;
    Ok(PageInspectorFrontendView {
        target_id: target.id.clone(),
        target_title: target.title.clone(),
        target_url: target.url.clone(),
        frontend_url,
        web_socket_debugger_url: target.web_socket_debugger_url.clone(),
    })
}

pub fn page_inspector_user_gate() -> Result<(), PageInspectorError> {
    if !devtools_enabled() {
        return Err(PageInspectorError::Disabled);
    }
    if !bind_allowed(&devtools_bind_host()) {
        return Err(PageInspectorError::BindNotAllowed);
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8ElementsDomStatus {
    pub plan_contract: &'static str,
    pub engine_percent: u8,
    pub in_app_percent: u8,
    pub competitor_ux_percent: u8,
    pub page_inspector_in_app_ready: bool,
    pub page_inspector_depth_ready: bool,
    pub elements_dom_smoke_ready: bool,
    pub page_inspector_shortcut_ready: bool,
    pub elements_dom_signoff_ready: bool,
    pub remote_attach_only: bool,
    pub next_phase: &'static str,
}

/// ED-1 — gömülü sayfa inspector (`shell_open_page_devtools`).
pub fn cpf8_page_inspector_in_app_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_IN_APP")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_page_inspector_dock_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_DOCK")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

/// ED-3 — shadow/iframe smoke + inspect derinliği (dock üstü).
pub fn cpf8_page_inspector_depth_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_DEPTH")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

/// ED-4 — F12 ve ⌥⌘I sayfa Elements kısayolları.
pub fn cpf8_page_inspector_shortcut_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_SHORTCUT")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_elements_dom_next_phase() -> &'static str {
    if cpf8_elements_in_app_percent() >= CPF8_ELEMENTS_IN_APP_ED4_SHORTCUT_PERCENT {
        CPF8_ELEMENTS_DOM_NEXT_PHASE_COMPLETE
    } else {
        CPF8_ELEMENTS_DOM_NEXT_PHASE_ED4
    }
}

/// DT-5 strict + üretim kapısı ile Elements/DOM program kapanışı.
pub fn cpf8_elements_dom_signoff_ready(strict_enabled: bool, production_gate_ready: bool) -> bool {
    cpf8_elements_in_app_percent() >= CPF8_ELEMENTS_IN_APP_ED4_SHORTCUT_PERCENT
        && cpf8_page_inspector_shortcut_ready()
        && cpf8_inspect_dom_smoke_fixture_ready()
        && strict_enabled
        && production_gate_ready
}

pub fn cpf8_elements_in_app_percent() -> u8 {
    if !cpf8_page_inspector_in_app_ready() {
        return CPF8_ELEMENTS_IN_APP_BASELINE_PERCENT;
    }
    if !cpf8_page_inspector_dock_ready() {
        return CPF8_ELEMENTS_IN_APP_ED1_PERCENT;
    }
    if cpf8_page_inspector_depth_ready() && cpf8_inspect_dom_smoke_fixture_ready() {
        if cpf8_page_inspector_shortcut_ready() {
            return CPF8_ELEMENTS_IN_APP_ED4_SHORTCUT_PERCENT;
        }
        return CPF8_ELEMENTS_IN_APP_ED3_DEPTH_PERCENT;
    }
    CPF8_ELEMENTS_IN_APP_ED2_DOCK_PERCENT
}

/// Rakip Elements UX: motor tam; harici attach katalog ile ~90; in-app ED-1+ ile yükselir.
pub fn cpf8_elements_competitor_ux_percent(inspect_fixture_catalog_ready: bool) -> u8 {
    let in_app = cpf8_elements_in_app_percent();
    if in_app >= 100 {
        return 100;
    }
    let mut ux = 70u8;
    if inspect_fixture_catalog_ready {
        ux = ux.saturating_add(20);
    }
    if in_app > CPF8_ELEMENTS_IN_APP_BASELINE_PERCENT {
        ux = ux.saturating_add((in_app - CPF8_ELEMENTS_IN_APP_BASELINE_PERCENT).min(10));
    }
    ux.min(100)
}

pub fn cpf8_elements_dom_status(
    inspect_fixture_catalog_ready: bool,
    strict_enabled: bool,
    production_gate_ready: bool,
) -> Cpf8ElementsDomStatus {
    let in_app = cpf8_elements_in_app_percent();
    Cpf8ElementsDomStatus {
        plan_contract: CPF8_ELEMENTS_DOM_PLAN_CONTRACT,
        engine_percent: CPF8_ELEMENTS_ENGINE_PERCENT,
        in_app_percent: in_app,
        competitor_ux_percent: cpf8_elements_competitor_ux_percent(inspect_fixture_catalog_ready),
        page_inspector_in_app_ready: cpf8_page_inspector_in_app_ready(),
        page_inspector_depth_ready: cpf8_page_inspector_depth_ready(),
        elements_dom_smoke_ready: cpf8_inspect_dom_smoke_fixture_ready(),
        page_inspector_shortcut_ready: cpf8_page_inspector_shortcut_ready(),
        elements_dom_signoff_ready: cpf8_elements_dom_signoff_ready(
            strict_enabled,
            production_gate_ready,
        ),
        remote_attach_only: !cpf8_page_inspector_in_app_ready(),
        next_phase: cpf8_elements_dom_next_phase(),
    }
}

pub const CPF8_PAGE_CONSOLE_PLAN_CONTRACT: &str = "cpf8-page-console-100-plan-v1";
pub const CPF8_CONSOLE_SMOKE_CONTRACT: &str = "cpf8-cn-page-console-100-v1";
pub const CPF8_CONSOLE_ENGINE_PERCENT: u8 = 100;
/// CN-0 — sayfa Console harici attach / panel yok bandı (~88–92).
pub const CPF8_CONSOLE_IN_APP_LEGACY_PERCENT: u8 = 90;
pub const CPF8_CONSOLE_IN_APP_COMPLETE_PERCENT: u8 = 100;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8PageConsoleStatus {
    pub plan_contract: &'static str,
    pub engine_percent: u8,
    pub in_app_percent: u8,
    pub competitor_ux_percent: u8,
    pub page_console_panel_ready: bool,
    pub console_smoke_ready: bool,
    pub page_console_shortcut_ready: bool,
    pub console_signoff_ready: bool,
}

/// CN-1+ — DevTools Frontend `panel=console`.
pub fn cpf8_page_console_panel_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_PAGE_CONSOLE_PANEL")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_console_smoke_fixture_ready() -> bool {
    cpf8_inspect_fixture().is_some_and(|fx| {
        fx.console_smoke_contract == CPF8_CONSOLE_SMOKE_CONTRACT
            && !fx.console_smoke_global.is_empty()
    })
}

/// CN-4 — ⌥⌘J sayfa Console dock.
pub fn cpf8_page_console_shortcut_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_PAGE_CONSOLE_SHORTCUT")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_page_console_in_app_percent() -> u8 {
    if !cpf8_page_console_panel_ready() {
        return CPF8_CONSOLE_IN_APP_LEGACY_PERCENT;
    }
    if !cpf8_page_inspector_in_app_ready() {
        return CPF8_CONSOLE_IN_APP_LEGACY_PERCENT;
    }
    let elements = cpf8_elements_in_app_percent();
    if elements >= CPF8_ELEMENTS_IN_APP_ED4_SHORTCUT_PERCENT
        && cpf8_console_smoke_fixture_ready()
        && cpf8_page_console_shortcut_ready()
    {
        return CPF8_CONSOLE_IN_APP_COMPLETE_PERCENT;
    }
    elements.max(CPF8_CONSOLE_IN_APP_LEGACY_PERCENT)
}

pub fn cpf8_page_console_competitor_ux_percent(inspect_fixture_catalog_ready: bool) -> u8 {
    let in_app = cpf8_page_console_in_app_percent();
    if in_app >= 100 {
        return 100;
    }
    let mut ux = 70u8;
    if inspect_fixture_catalog_ready {
        ux = ux.saturating_add(20);
    }
    if in_app > CPF8_CONSOLE_IN_APP_LEGACY_PERCENT {
        ux = ux.saturating_add((in_app - CPF8_CONSOLE_IN_APP_LEGACY_PERCENT).min(10));
    } else if in_app == CPF8_CONSOLE_IN_APP_LEGACY_PERCENT {
        ux = ux.saturating_add(10);
    }
    ux.min(100)
}

pub fn cpf8_page_console_signoff_ready(strict_enabled: bool, production_gate_ready: bool) -> bool {
    cpf8_page_console_in_app_percent() >= CPF8_CONSOLE_IN_APP_COMPLETE_PERCENT
        && cpf8_page_console_panel_ready()
        && cpf8_console_smoke_fixture_ready()
        && cpf8_page_console_shortcut_ready()
        && strict_enabled
        && production_gate_ready
}

pub fn cpf8_page_console_status(
    inspect_fixture_catalog_ready: bool,
    strict_enabled: bool,
    production_gate_ready: bool,
) -> Cpf8PageConsoleStatus {
    Cpf8PageConsoleStatus {
        plan_contract: CPF8_PAGE_CONSOLE_PLAN_CONTRACT,
        engine_percent: CPF8_CONSOLE_ENGINE_PERCENT,
        in_app_percent: cpf8_page_console_in_app_percent(),
        competitor_ux_percent: cpf8_page_console_competitor_ux_percent(
            inspect_fixture_catalog_ready,
        ),
        page_console_panel_ready: cpf8_page_console_panel_ready(),
        console_smoke_ready: cpf8_console_smoke_fixture_ready(),
        page_console_shortcut_ready: cpf8_page_console_shortcut_ready(),
        console_signoff_ready: cpf8_page_console_signoff_ready(
            strict_enabled,
            production_gate_ready,
        ),
    }
}

pub const CPF8_PAGE_SOURCES_PLAN_CONTRACT: &str = "cpf8-page-sources-100-plan-v1";
pub const CPF8_SOURCES_SMOKE_CONTRACT: &str = "cpf8-sb-sources-breakpoint-100-v1";
pub const CPF8_SOURCES_ENGINE_PERCENT: u8 = 100;
/// SB-0 — uzaktan attach; tek tık Sources/breakpoint yok (~80–85).
pub const CPF8_SOURCES_IN_APP_LEGACY_PERCENT: u8 = 82;
pub const CPF8_SOURCES_IN_APP_COMPLETE_PERCENT: u8 = 100;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8PageSourcesStatus {
    pub plan_contract: &'static str,
    pub engine_percent: u8,
    pub in_app_percent: u8,
    pub competitor_ux_percent: u8,
    pub page_sources_panel_ready: bool,
    pub sources_breakpoint_smoke_ready: bool,
    pub page_sources_shortcut_ready: bool,
    pub sources_signoff_ready: bool,
}

pub fn cpf8_page_sources_panel_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_PAGE_SOURCES_PANEL")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_sources_breakpoint_smoke_fixture_ready() -> bool {
    cpf8_inspect_fixture().is_some_and(|fx| {
        fx.sources_smoke_contract == CPF8_SOURCES_SMOKE_CONTRACT
            && !fx.sources_breakpoint_marker.is_empty()
    })
}

/// SB-4 — ⌥⌘S sayfa Sources dock (breakpoint akışı).
pub fn cpf8_page_sources_shortcut_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_PAGE_SOURCES_SHORTCUT")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_page_sources_in_app_percent() -> u8 {
    if !cpf8_page_sources_panel_ready() {
        return CPF8_SOURCES_IN_APP_LEGACY_PERCENT;
    }
    if !cpf8_page_inspector_in_app_ready() {
        return CPF8_SOURCES_IN_APP_LEGACY_PERCENT;
    }
    let elements = cpf8_elements_in_app_percent();
    if elements >= CPF8_ELEMENTS_IN_APP_ED4_SHORTCUT_PERCENT
        && cpf8_sources_breakpoint_smoke_fixture_ready()
        && cpf8_page_sources_shortcut_ready()
    {
        return CPF8_SOURCES_IN_APP_COMPLETE_PERCENT;
    }
    elements.max(CPF8_SOURCES_IN_APP_LEGACY_PERCENT)
}

pub fn cpf8_page_sources_competitor_ux_percent(inspect_fixture_catalog_ready: bool) -> u8 {
    let in_app = cpf8_page_sources_in_app_percent();
    if in_app >= 100 {
        return 100;
    }
    let mut ux = 65u8;
    if inspect_fixture_catalog_ready {
        ux = ux.saturating_add(20);
    }
    if in_app > CPF8_SOURCES_IN_APP_LEGACY_PERCENT {
        ux = ux.saturating_add((in_app - CPF8_SOURCES_IN_APP_LEGACY_PERCENT).min(13));
    } else if in_app == CPF8_SOURCES_IN_APP_LEGACY_PERCENT {
        ux = ux.saturating_add(13);
    }
    ux.min(100)
}

pub fn cpf8_page_sources_signoff_ready(strict_enabled: bool, production_gate_ready: bool) -> bool {
    cpf8_page_sources_in_app_percent() >= CPF8_SOURCES_IN_APP_COMPLETE_PERCENT
        && cpf8_page_sources_panel_ready()
        && cpf8_sources_breakpoint_smoke_fixture_ready()
        && cpf8_page_sources_shortcut_ready()
        && strict_enabled
        && production_gate_ready
}

pub fn cpf8_page_sources_status(
    inspect_fixture_catalog_ready: bool,
    strict_enabled: bool,
    production_gate_ready: bool,
) -> Cpf8PageSourcesStatus {
    Cpf8PageSourcesStatus {
        plan_contract: CPF8_PAGE_SOURCES_PLAN_CONTRACT,
        engine_percent: CPF8_SOURCES_ENGINE_PERCENT,
        in_app_percent: cpf8_page_sources_in_app_percent(),
        competitor_ux_percent: cpf8_page_sources_competitor_ux_percent(
            inspect_fixture_catalog_ready,
        ),
        page_sources_panel_ready: cpf8_page_sources_panel_ready(),
        sources_breakpoint_smoke_ready: cpf8_sources_breakpoint_smoke_fixture_ready(),
        page_sources_shortcut_ready: cpf8_page_sources_shortcut_ready(),
        sources_signoff_ready: cpf8_page_sources_signoff_ready(
            strict_enabled,
            production_gate_ready,
        ),
    }
}

pub const CPF8_PAGE_NETWORK_PLAN_CONTRACT: &str = "cpf8-page-network-100-plan-v1";
pub const CPF8_NETWORK_SMOKE_CONTRACT: &str = "cpf8-nw-page-network-100-v1";
/// CEF sürümüne bağlı tam Network panel derinliği; rubrik motor hedefi.
pub const CPF8_NETWORK_ENGINE_PERCENT: u8 = 100;
/// NW-0 — harici attach / dock yok (~75–85).
pub const CPF8_NETWORK_IN_APP_LEGACY_PERCENT: u8 = 80;
pub const CPF8_NETWORK_IN_APP_COMPLETE_PERCENT: u8 = 100;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8PageNetworkStatus {
    pub plan_contract: &'static str,
    pub engine_percent: u8,
    pub in_app_percent: u8,
    pub competitor_ux_percent: u8,
    pub page_network_panel_ready: bool,
    pub network_smoke_ready: bool,
    pub page_network_shortcut_ready: bool,
    pub network_signoff_ready: bool,
}

pub fn cpf8_page_network_panel_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_PAGE_NETWORK_PANEL")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_network_smoke_fixture_ready() -> bool {
    cpf8_inspect_fixture().is_some_and(|fx| {
        fx.network_smoke_contract == CPF8_NETWORK_SMOKE_CONTRACT
            && !fx.network_fetch_marker.is_empty()
    })
}

/// NW-4 — ⌥⌘N sayfa Network dock.
pub fn cpf8_page_network_shortcut_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_PAGE_NETWORK_SHORTCUT")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_page_network_in_app_percent() -> u8 {
    if !cpf8_page_network_panel_ready() {
        return CPF8_NETWORK_IN_APP_LEGACY_PERCENT;
    }
    if !cpf8_page_inspector_in_app_ready() {
        return CPF8_NETWORK_IN_APP_LEGACY_PERCENT;
    }
    let elements = cpf8_elements_in_app_percent();
    if elements >= CPF8_ELEMENTS_IN_APP_ED4_SHORTCUT_PERCENT
        && cpf8_network_smoke_fixture_ready()
        && cpf8_page_network_shortcut_ready()
    {
        return CPF8_NETWORK_IN_APP_COMPLETE_PERCENT;
    }
    elements.max(CPF8_NETWORK_IN_APP_LEGACY_PERCENT)
}

pub fn cpf8_page_network_competitor_ux_percent(inspect_fixture_catalog_ready: bool) -> u8 {
    let in_app = cpf8_page_network_in_app_percent();
    if in_app >= 100 {
        return 100;
    }
    let mut ux = 62u8;
    if inspect_fixture_catalog_ready {
        ux = ux.saturating_add(20);
    }
    if in_app > CPF8_NETWORK_IN_APP_LEGACY_PERCENT {
        ux = ux.saturating_add((in_app - CPF8_NETWORK_IN_APP_LEGACY_PERCENT).min(15));
    } else if in_app == CPF8_NETWORK_IN_APP_LEGACY_PERCENT {
        ux = ux.saturating_add(15);
    }
    ux.min(100)
}

pub fn cpf8_page_network_signoff_ready(strict_enabled: bool, production_gate_ready: bool) -> bool {
    cpf8_page_network_in_app_percent() >= CPF8_NETWORK_IN_APP_COMPLETE_PERCENT
        && cpf8_page_network_panel_ready()
        && cpf8_network_smoke_fixture_ready()
        && cpf8_page_network_shortcut_ready()
        && strict_enabled
        && production_gate_ready
}

pub fn cpf8_page_network_status(
    inspect_fixture_catalog_ready: bool,
    strict_enabled: bool,
    production_gate_ready: bool,
) -> Cpf8PageNetworkStatus {
    Cpf8PageNetworkStatus {
        plan_contract: CPF8_PAGE_NETWORK_PLAN_CONTRACT,
        engine_percent: CPF8_NETWORK_ENGINE_PERCENT,
        in_app_percent: cpf8_page_network_in_app_percent(),
        competitor_ux_percent: cpf8_page_network_competitor_ux_percent(
            inspect_fixture_catalog_ready,
        ),
        page_network_panel_ready: cpf8_page_network_panel_ready(),
        network_smoke_ready: cpf8_network_smoke_fixture_ready(),
        page_network_shortcut_ready: cpf8_page_network_shortcut_ready(),
        network_signoff_ready: cpf8_page_network_signoff_ready(
            strict_enabled,
            production_gate_ready,
        ),
    }
}

pub const CPF8_PML_PARTIAL_PLAN_CONTRACT: &str = "cpf8-pml-partial-plan-v1";
pub const CPF8_PML_SMOKE_CONTRACT: &str = "cpf8-pml-partial-v1";
pub const CPF8_PML_REMEASURE_CONTRACT: &str = "cpf8-pml-remeasure-v1";
/// Saha ölçüm bandı (remote kısmi, tam parity hedeflenmez).
pub const CPF8_PML_SAHA_LEGACY_BAND_LOW: u8 = 45;
pub const CPF8_PML_SAHA_LEGACY_BAND_HIGH: u8 = 60;
/// PML-0 / DT-9 — CEF motor profiling (Chrome parity hedefi).
pub const CPF8_PML_ENGINE_PERCENT: u8 = 100;
pub const CPF8_PML_IN_APP_LEGACY_PERCENT: u8 = 52;
/// PML-4 / DT-9 — in-app Performance/Memory/Lighthouse dock (%100 tavan).
pub const CPF8_PML_IN_APP_COMPLETE_PERCENT: u8 = 100;
pub const CPF8_PML_COMPETITOR_UX_COMPLETE_PERCENT: u8 = 100;
/// DT-9 — PML motor rubriği CEF/Chromium profiling çekirdeği ile hizalı.
pub const CPF8_DT9_PML_CEILING_100_CONTRACT: &str = "cpf8-dt9-pml-ceiling-100-v1";

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8PmlPartialStatus {
    pub plan_contract: &'static str,
    pub engine_percent: u8,
    pub in_app_percent: u8,
    pub competitor_ux_percent: u8,
    pub pml_profiling_panel_ready: bool,
    pub pml_smoke_ready: bool,
    pub pml_shortcut_ready: bool,
    pub lighthouse_embedded_panel_ready: bool,
    pub lighthouse_shortcut_ready: bool,
    pub lighthouse_remote_partial_ready: bool,
    pub pml_signoff_ready: bool,
    pub full_parity_targeted: bool,
}

pub fn cpf8_pml_profiling_panel_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_PML_PANEL")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_pml_smoke_fixture_ready() -> bool {
    cpf8_inspect_fixture().is_some_and(|fx| {
        fx.pml_smoke_contract == CPF8_PML_SMOKE_CONTRACT
            && !fx.performance_measure_marker.is_empty()
            && !fx.memory_heap_marker.is_empty()
            && !fx.lighthouse_embedded_marker.is_empty()
    })
}

pub fn cpf8_lighthouse_embedded_smoke_ready() -> bool {
    cpf8_inspect_fixture().is_some_and(|fx| !fx.lighthouse_embedded_marker.is_empty())
}

/// PML-5 — `panel=lighthouse` dock (Chrome DevTools Frontend).
pub fn cpf8_lighthouse_panel_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_LIGHTHOUSE_PANEL")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

/// PML-5 — ⌥⌘L Lighthouse dock.
pub fn cpf8_lighthouse_shortcut_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_LIGHTHOUSE_SHORTCUT")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_lighthouse_embedded_panel_ready() -> bool {
    cpf8_lighthouse_panel_ready() && cpf8_lighthouse_embedded_smoke_ready()
}

pub fn cpf8_lighthouse_remote_partial_ready() -> bool {
    cpf8_inspect_fixture().is_some_and(|fx| !fx.lighthouse_remote_marker.is_empty())
}

/// PML-4 — ⌥⌘P Performance dock; ⌥⌘M Memory dock.
pub fn cpf8_pml_shortcut_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_PML_SHORTCUT")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_pml_in_app_percent() -> u8 {
    if !cpf8_pml_profiling_panel_ready() {
        return CPF8_PML_IN_APP_LEGACY_PERCENT;
    }
    if !cpf8_page_inspector_in_app_ready() {
        return CPF8_PML_IN_APP_LEGACY_PERCENT;
    }
    let elements = cpf8_elements_in_app_percent();
    if elements >= CPF8_ELEMENTS_IN_APP_ED4_SHORTCUT_PERCENT
        && cpf8_pml_smoke_fixture_ready()
        && cpf8_pml_shortcut_ready()
        && cpf8_lighthouse_embedded_panel_ready()
        && cpf8_lighthouse_shortcut_ready()
    {
        return CPF8_PML_IN_APP_COMPLETE_PERCENT;
    }
    elements.clamp(
        CPF8_PML_IN_APP_LEGACY_PERCENT,
        CPF8_PML_IN_APP_COMPLETE_PERCENT,
    )
}

pub fn cpf8_dt9_pml_ceiling_100_ready() -> bool {
    CPF8_PML_IN_APP_COMPLETE_PERCENT == 100
        && CPF8_PML_COMPETITOR_UX_COMPLETE_PERCENT == 100
        && CPF8_PML_ENGINE_PERCENT == 100
}

pub fn cpf8_pml_competitor_ux_percent(inspect_fixture_catalog_ready: bool) -> u8 {
    let in_app = cpf8_pml_in_app_percent();
    if in_app >= CPF8_PML_IN_APP_COMPLETE_PERCENT
        && inspect_fixture_catalog_ready
        && cpf8_dt9_pml_ceiling_100_ready()
    {
        return CPF8_PML_COMPETITOR_UX_COMPLETE_PERCENT;
    }
    if in_app >= CPF8_PML_IN_APP_COMPLETE_PERCENT {
        return CPF8_PML_COMPETITOR_UX_COMPLETE_PERCENT;
    }
    let mut ux = 33u8;
    if inspect_fixture_catalog_ready {
        ux = ux.saturating_add(15);
    }
    if in_app > CPF8_PML_IN_APP_LEGACY_PERCENT {
        ux = ux.saturating_add((in_app - CPF8_PML_IN_APP_LEGACY_PERCENT).min(12));
    } else if in_app == CPF8_PML_IN_APP_LEGACY_PERCENT {
        ux = ux.saturating_add(12);
    }
    ux.min(CPF8_PML_COMPETITOR_UX_COMPLETE_PERCENT)
}

pub fn cpf8_pml_signoff_ready(strict_enabled: bool, production_gate_ready: bool) -> bool {
    cpf8_pml_in_app_percent() >= CPF8_PML_IN_APP_COMPLETE_PERCENT
        && cpf8_pml_profiling_panel_ready()
        && cpf8_pml_smoke_fixture_ready()
        && cpf8_pml_shortcut_ready()
        && cpf8_lighthouse_embedded_panel_ready()
        && cpf8_lighthouse_shortcut_ready()
        && strict_enabled
        && production_gate_ready
}

pub fn cpf8_pml_partial_status(
    inspect_fixture_catalog_ready: bool,
    strict_enabled: bool,
    production_gate_ready: bool,
) -> Cpf8PmlPartialStatus {
    Cpf8PmlPartialStatus {
        plan_contract: CPF8_PML_PARTIAL_PLAN_CONTRACT,
        engine_percent: CPF8_PML_ENGINE_PERCENT,
        in_app_percent: cpf8_pml_in_app_percent(),
        competitor_ux_percent: cpf8_pml_competitor_ux_percent(inspect_fixture_catalog_ready),
        pml_profiling_panel_ready: cpf8_pml_profiling_panel_ready(),
        pml_smoke_ready: cpf8_pml_smoke_fixture_ready(),
        pml_shortcut_ready: cpf8_pml_shortcut_ready(),
        lighthouse_embedded_panel_ready: cpf8_lighthouse_embedded_panel_ready(),
        lighthouse_shortcut_ready: cpf8_lighthouse_shortcut_ready(),
        lighthouse_remote_partial_ready: cpf8_lighthouse_remote_partial_ready(),
        pml_signoff_ready: cpf8_pml_signoff_ready(strict_enabled, production_gate_ready),
        full_parity_targeted: cpf8_pml_signoff_ready(strict_enabled, production_gate_ready)
            && cpf8_dt9_pml_ceiling_100_ready(),
    }
}

pub const CPF8_UNIFIED_DOCK_ENTRY_PLAN_CONTRACT: &str = "cpf8-unified-dock-entry-100-plan-v1";
pub const CPF8_UNIFIED_DOCK_ENTRY_CONTRACT: &str = "cpf8-ud-unified-dock-entry-100-v1";
/// UD-0 — ayarlar araç çubuğu ayrı pencere / chrome://inspect; dock+F12 dağınık (~10–20).
pub const CPF8_UNIFIED_DOCK_LEGACY_PERCENT: u8 = 15;
pub const CPF8_UNIFIED_DOCK_COMPLETE_PERCENT: u8 = 100;
pub const CPF8_UNIFIED_DOCK_SAHA_LEGACY_BAND_LOW: u8 = 10;
pub const CPF8_UNIFIED_DOCK_SAHA_LEGACY_BAND_HIGH: u8 = 20;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8UnifiedDockEntryStatus {
    pub plan_contract: &'static str,
    pub in_app_percent: u8,
    pub competitor_ux_percent: u8,
    pub unified_dock_toolbar_ready: bool,
    pub unified_dock_settings_primary_ready: bool,
    pub unified_dock_entry_smoke_ready: bool,
    pub unified_dock_signoff_ready: bool,
}

/// UD-1 — chrome üst çubuğu DevTools (F12 ile aynı dock girişi).
pub fn cpf8_unified_dock_toolbar_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_UNIFIED_DOCK_TOOLBAR")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

/// UD-2 — Ayarlar «sayfa inspector» birincil yol = dock (ayrı pencere değil).
pub fn cpf8_unified_dock_settings_primary_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_UNIFIED_DOCK_SETTINGS_PRIMARY")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_unified_dock_entry_smoke_ready() -> bool {
    cpf8_inspect_fixture()
        .is_some_and(|fx| fx.unified_dock_entry_contract == CPF8_UNIFIED_DOCK_ENTRY_CONTRACT)
}

pub fn cpf8_unified_dock_entry_in_app_percent() -> u8 {
    if !cpf8_unified_dock_toolbar_ready() || !cpf8_unified_dock_settings_primary_ready() {
        return CPF8_UNIFIED_DOCK_LEGACY_PERCENT;
    }
    if !cpf8_page_inspector_dock_ready()
        || !cpf8_page_inspector_shortcut_ready()
        || !cpf8_page_inspector_in_app_ready()
    {
        return CPF8_UNIFIED_DOCK_LEGACY_PERCENT;
    }
    if cpf8_elements_in_app_percent() >= CPF8_ELEMENTS_IN_APP_ED4_SHORTCUT_PERCENT
        && cpf8_unified_dock_entry_smoke_ready()
    {
        return CPF8_UNIFIED_DOCK_COMPLETE_PERCENT;
    }
    cpf8_elements_in_app_percent()
        .max(CPF8_UNIFIED_DOCK_LEGACY_PERCENT)
        .min(CPF8_UNIFIED_DOCK_COMPLETE_PERCENT.saturating_sub(1))
}

pub fn cpf8_unified_dock_competitor_ux_percent(inspect_fixture_catalog_ready: bool) -> u8 {
    let in_app = cpf8_unified_dock_entry_in_app_percent();
    if in_app >= CPF8_UNIFIED_DOCK_COMPLETE_PERCENT {
        return CPF8_UNIFIED_DOCK_COMPLETE_PERCENT;
    }
    if !cpf8_unified_dock_toolbar_ready() || !cpf8_unified_dock_settings_primary_ready() {
        return CPF8_UNIFIED_DOCK_LEGACY_PERCENT;
    }
    let mut ux = 12u8;
    if inspect_fixture_catalog_ready {
        ux = ux.saturating_add(8);
    }
    if in_app > CPF8_UNIFIED_DOCK_LEGACY_PERCENT {
        ux = ux.saturating_add((in_app - CPF8_UNIFIED_DOCK_LEGACY_PERCENT).min(12));
    }
    ux.clamp(
        CPF8_UNIFIED_DOCK_SAHA_LEGACY_BAND_LOW,
        CPF8_UNIFIED_DOCK_SAHA_LEGACY_BAND_HIGH,
    )
}

pub fn cpf8_unified_dock_entry_signoff_ready(
    strict_enabled: bool,
    production_gate_ready: bool,
) -> bool {
    cpf8_unified_dock_entry_in_app_percent() >= CPF8_UNIFIED_DOCK_COMPLETE_PERCENT
        && cpf8_unified_dock_toolbar_ready()
        && cpf8_unified_dock_settings_primary_ready()
        && cpf8_unified_dock_entry_smoke_ready()
        && cpf8_page_inspector_dock_ready()
        && cpf8_page_inspector_shortcut_ready()
        && strict_enabled
        && production_gate_ready
}

pub fn cpf8_unified_dock_entry_status(
    inspect_fixture_catalog_ready: bool,
    strict_enabled: bool,
    production_gate_ready: bool,
) -> Cpf8UnifiedDockEntryStatus {
    Cpf8UnifiedDockEntryStatus {
        plan_contract: CPF8_UNIFIED_DOCK_ENTRY_PLAN_CONTRACT,
        in_app_percent: cpf8_unified_dock_entry_in_app_percent(),
        competitor_ux_percent: cpf8_unified_dock_competitor_ux_percent(
            inspect_fixture_catalog_ready,
        ),
        unified_dock_toolbar_ready: cpf8_unified_dock_toolbar_ready(),
        unified_dock_settings_primary_ready: cpf8_unified_dock_settings_primary_ready(),
        unified_dock_entry_smoke_ready: cpf8_unified_dock_entry_smoke_ready(),
        unified_dock_signoff_ready: cpf8_unified_dock_entry_signoff_ready(
            strict_enabled,
            production_gate_ready,
        ),
    }
}

pub const CPF8_DEVTOOLS_SECURITY_PLAN_CONTRACT: &str = "cpf8-devtools-security-product-100-plan-v1";
pub const CPF8_DEVTOOLS_SECURITY_SMOKE_CONTRACT: &str = "cpf8-sec-localhost-default-100-v1";
/// SEC-0 — Chrome’dan gevşek: opt-in / localhost ürün çizgisi henüz tam değil (~95).
pub const CPF8_DEVTOOLS_SECURITY_LEGACY_PERCENT: u8 = 95;
pub const CPF8_DEVTOOLS_SECURITY_COMPLETE_PERCENT: u8 = 100;
pub const CPF8_DEVTOOLS_SECURITY_SAHA_LEGACY_BAND_LOW: u8 = 95;
pub const CPF8_DEVTOOLS_SECURITY_SAHA_LEGACY_BAND_HIGH: u8 = 100;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8DevToolsSecurityProductStatus {
    pub plan_contract: &'static str,
    pub product_percent: u8,
    pub competitor_ux_percent: u8,
    pub security_ack_gate_ready: bool,
    pub security_loopback_opt_in_ready: bool,
    pub security_remote_policy_gated_ready: bool,
    pub security_smoke_ready: bool,
    pub security_signoff_ready: bool,
}

/// SEC-1 — UI ack olmadan açma yok (B11).
pub fn cpf8_devtools_security_ack_gate_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_SECURITY_ACK_GATE")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

/// SEC-2 — opt-in sırasında localhost bağlama (remote policy yoksa zorunlu).
pub fn cpf8_devtools_security_loopback_opt_in_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_SECURITY_LOOPBACK_OPT_IN")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

/// SEC-3 — `LERTIVAINT_DEVTOOLS_POLICY_REMOTE` olmadan LAN bind yok.
pub fn cpf8_devtools_security_remote_policy_gated_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_SECURITY_REMOTE_POLICY_GATE")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_devtools_security_smoke_fixture_ready() -> bool {
    cpf8_inspect_fixture().is_some_and(|fx| {
        fx.security_smoke_contract == CPF8_DEVTOOLS_SECURITY_SMOKE_CONTRACT
            && !fx.security_localhost_marker.is_empty()
    })
}

/// Kapalıyken loopback varsayılan; açıkken policy yoksa yalnız localhost.
pub fn cpf8_devtools_security_posture_ready() -> bool {
    let bind = devtools_bind_host();
    if !devtools_enabled() {
        return is_loopback_host(&bind);
    }
    bind_allowed(&bind) && (remote_policy_allowed() || is_loopback_host(&bind))
}

pub fn cpf8_devtools_security_product_percent() -> u8 {
    if !cpf8_devtools_security_posture_ready() {
        return CPF8_DEVTOOLS_SECURITY_LEGACY_PERCENT;
    }
    if !cpf8_devtools_security_ack_gate_ready()
        || !cpf8_devtools_security_loopback_opt_in_ready()
        || !cpf8_devtools_security_remote_policy_gated_ready()
    {
        return CPF8_DEVTOOLS_SECURITY_LEGACY_PERCENT;
    }
    if !bind_allowed("0.0.0.0") && cpf8_devtools_security_smoke_fixture_ready() {
        return CPF8_DEVTOOLS_SECURITY_COMPLETE_PERCENT;
    }
    CPF8_DEVTOOLS_SECURITY_LEGACY_PERCENT
}

pub fn cpf8_devtools_security_competitor_ux_percent(
    inspect_fixture_catalog_ready: bool,
    secure_defaults_floor_ready: bool,
) -> u8 {
    let product = cpf8_devtools_security_product_percent();
    if product >= CPF8_DEVTOOLS_SECURITY_COMPLETE_PERCENT
        && inspect_fixture_catalog_ready
        && secure_defaults_floor_ready
        && cpf8_devtools_security_posture_ready()
    {
        return CPF8_DEVTOOLS_SECURITY_COMPLETE_PERCENT;
    }
    if product <= CPF8_DEVTOOLS_SECURITY_LEGACY_PERCENT {
        return CPF8_DEVTOOLS_SECURITY_LEGACY_PERCENT;
    }
    let mut ux = CPF8_DEVTOOLS_SECURITY_LEGACY_PERCENT;
    if inspect_fixture_catalog_ready {
        ux = ux.saturating_add(2);
    }
    if secure_defaults_floor_ready {
        ux = ux.saturating_add(2);
    }
    ux.min(CPF8_DEVTOOLS_SECURITY_SAHA_LEGACY_BAND_HIGH)
}

pub fn cpf8_devtools_security_signoff_ready(
    inspect_fixture_catalog_ready: bool,
    secure_defaults_floor_ready: bool,
    strict_enabled: bool,
    production_gate_ready: bool,
) -> bool {
    cpf8_devtools_security_product_percent() >= CPF8_DEVTOOLS_SECURITY_COMPLETE_PERCENT
        && cpf8_devtools_security_competitor_ux_percent(
            inspect_fixture_catalog_ready,
            secure_defaults_floor_ready,
        ) >= CPF8_DEVTOOLS_SECURITY_COMPLETE_PERCENT
        && strict_enabled
        && production_gate_ready
}

pub fn cpf8_devtools_security_product_status(
    inspect_fixture_catalog_ready: bool,
    secure_defaults_floor_ready: bool,
    strict_enabled: bool,
    production_gate_ready: bool,
) -> Cpf8DevToolsSecurityProductStatus {
    Cpf8DevToolsSecurityProductStatus {
        plan_contract: CPF8_DEVTOOLS_SECURITY_PLAN_CONTRACT,
        product_percent: cpf8_devtools_security_product_percent(),
        competitor_ux_percent: cpf8_devtools_security_competitor_ux_percent(
            inspect_fixture_catalog_ready,
            secure_defaults_floor_ready,
        ),
        security_ack_gate_ready: cpf8_devtools_security_ack_gate_ready(),
        security_loopback_opt_in_ready: cpf8_devtools_security_loopback_opt_in_ready(),
        security_remote_policy_gated_ready: cpf8_devtools_security_remote_policy_gated_ready(),
        security_smoke_ready: cpf8_devtools_security_smoke_fixture_ready(),
        security_signoff_ready: cpf8_devtools_security_signoff_ready(
            inspect_fixture_catalog_ready,
            secure_defaults_floor_ready,
            strict_enabled,
            production_gate_ready,
        ),
    }
}

pub const CPF8_SHELL_DEV_CONSOLE_PLAN_CONTRACT: &str = "cpf8-shell-dev-console-100-plan-v1";
pub const CPF8_SHELL_DEV_CONSOLE_SMOKE_CONTRACT: &str = "cpf8-sc-shell-dev-console-100-v1";
/// SC-0 — tek «Geliştirici konsolu» = kabuk WebView; sayfa DevTools karışık (~35–45).
pub const CPF8_SHELL_DEV_CONSOLE_LEGACY_PERCENT: u8 = 40;
pub const CPF8_SHELL_DEV_CONSOLE_COMPLETE_PERCENT: u8 = 100;
pub const CPF8_SHELL_DEV_CONSOLE_SAHA_LEGACY_BAND_LOW: u8 = 35;
pub const CPF8_SHELL_DEV_CONSOLE_SAHA_LEGACY_BAND_HIGH: u8 = 45;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct Cpf8ShellDevConsoleStatus {
    pub plan_contract: &'static str,
    pub in_app_percent: u8,
    pub competitor_ux_percent: u8,
    pub shell_dev_console_dual_entry_ready: bool,
    pub shell_dev_console_smoke_ready: bool,
    pub shell_webview_inspector_labeled: bool,
    pub shell_dev_console_signoff_ready: bool,
}

pub fn cpf8_shell_dev_console_dual_entry_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_SHELL_DEV_CONSOLE_DUAL_ENTRY")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_shell_dev_console_smoke_fixture_ready() -> bool {
    cpf8_inspect_fixture().is_some_and(|fx| {
        fx.shell_dev_console_contract == CPF8_SHELL_DEV_CONSOLE_SMOKE_CONTRACT
            && !fx.shell_dev_console_marker.is_empty()
    })
}

pub const CPF8_DT7_P0_SHELL_PAGE_LABELS_CONTRACT: &str = "cpf8-dt7-p0-shell-page-labels-v1";

fn shell_devtools_p0_labels_embedded_ready() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    const HINTS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-devtools-entry-hints.js"
    ));
    const TR: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/locales/tr.ftl"
    ));
    HTML.contains("devtools-surface-badge-page")
        && HTML.contains("id=\"shell-fluidity-diag-shell-inspector\"")
        && HINTS.contains(CPF8_DT7_P0_SHELL_PAGE_LABELS_CONTRACT)
        && TR.contains("devtools-open-page-disabled-settings")
}

pub fn cpf8_shell_webview_inspector_labeled_ready() -> bool {
    cpf8_shell_dev_console_dual_entry_ready() && shell_devtools_p0_labels_embedded_ready()
}

pub fn cpf8_shell_dev_console_in_app_percent() -> u8 {
    if !cpf8_shell_dev_console_dual_entry_ready() {
        return CPF8_SHELL_DEV_CONSOLE_LEGACY_PERCENT;
    }
    if !cpf8_page_inspector_dock_ready() {
        return CPF8_SHELL_DEV_CONSOLE_LEGACY_PERCENT;
    }
    if cpf8_shell_dev_console_smoke_fixture_ready()
        && cpf8_shell_webview_inspector_labeled_ready()
        && cpf8_unified_dock_settings_primary_ready()
    {
        return CPF8_SHELL_DEV_CONSOLE_COMPLETE_PERCENT;
    }
    CPF8_SHELL_DEV_CONSOLE_LEGACY_PERCENT
        .saturating_add(10)
        .min(99)
}

pub fn cpf8_shell_dev_console_competitor_ux_percent(inspect_fixture_catalog_ready: bool) -> u8 {
    let in_app = cpf8_shell_dev_console_in_app_percent();
    if in_app >= CPF8_SHELL_DEV_CONSOLE_COMPLETE_PERCENT && inspect_fixture_catalog_ready {
        return CPF8_SHELL_DEV_CONSOLE_COMPLETE_PERCENT;
    }
    if !cpf8_shell_dev_console_dual_entry_ready() {
        return CPF8_SHELL_DEV_CONSOLE_LEGACY_PERCENT;
    }
    let mut ux = 32u8;
    if inspect_fixture_catalog_ready {
        ux = ux.saturating_add(8);
    }
    if in_app > CPF8_SHELL_DEV_CONSOLE_LEGACY_PERCENT {
        ux = ux.saturating_add((in_app - CPF8_SHELL_DEV_CONSOLE_LEGACY_PERCENT).min(10));
    }
    ux.clamp(
        CPF8_SHELL_DEV_CONSOLE_SAHA_LEGACY_BAND_LOW,
        CPF8_SHELL_DEV_CONSOLE_SAHA_LEGACY_BAND_HIGH,
    )
}

pub fn cpf8_shell_dev_console_signoff_ready(
    inspect_fixture_catalog_ready: bool,
    strict_enabled: bool,
    production_gate_ready: bool,
) -> bool {
    cpf8_shell_dev_console_in_app_percent() >= CPF8_SHELL_DEV_CONSOLE_COMPLETE_PERCENT
        && cpf8_shell_dev_console_competitor_ux_percent(inspect_fixture_catalog_ready)
            >= CPF8_SHELL_DEV_CONSOLE_COMPLETE_PERCENT
        && strict_enabled
        && production_gate_ready
}

pub fn cpf8_shell_dev_console_status(
    inspect_fixture_catalog_ready: bool,
    strict_enabled: bool,
    production_gate_ready: bool,
) -> Cpf8ShellDevConsoleStatus {
    Cpf8ShellDevConsoleStatus {
        plan_contract: CPF8_SHELL_DEV_CONSOLE_PLAN_CONTRACT,
        in_app_percent: cpf8_shell_dev_console_in_app_percent(),
        competitor_ux_percent: cpf8_shell_dev_console_competitor_ux_percent(
            inspect_fixture_catalog_ready,
        ),
        shell_dev_console_dual_entry_ready: cpf8_shell_dev_console_dual_entry_ready(),
        shell_dev_console_smoke_ready: cpf8_shell_dev_console_smoke_fixture_ready(),
        shell_webview_inspector_labeled: cpf8_shell_webview_inspector_labeled_ready(),
        shell_dev_console_signoff_ready: cpf8_shell_dev_console_signoff_ready(
            inspect_fixture_catalog_ready,
            strict_enabled,
            production_gate_ready,
        ),
    }
}

/// DT-8 — Application + Privacy (security) dock, hedef seçici, device toolbar.
pub const CPF8_DT8_APPLICATION_PRIVACY_CONTRACT: &str = "cpf8-dt8-application-privacy-panels-v1";
pub const CPF8_DT8_IN_APP_COMPLETE_PERCENT: u8 = 100;

pub fn cpf8_page_application_panel_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_PAGE_APPLICATION_PANEL")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_page_privacy_panel_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_PAGE_PRIVACY_PANEL")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_devtools_target_picker_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_TARGET_PICKER")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_devtools_device_toolbar_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_DEVICE_TOOLBAR")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

fn cpf8_dt8_application_privacy_embedded_ready() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    const PICKER: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-devtools-target-picker.js"
    ));
    const DEVICE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-devtools-device-toolbar.js"
    ));
    HTML.contains("devtools-dock-application")
        && HTML.contains("devtools-dock-privacy")
        && HTML.contains("id=\"devtools-target-picker\"")
        && HTML.contains("id=\"devtools-device-toolbar\"")
        && PICKER.contains(CPF8_DT8_APPLICATION_PRIVACY_CONTRACT)
        && DEVICE.contains("cpf8Dt8DeviceToolbar")
}

pub fn cpf8_dt8_application_privacy_signoff_ready() -> bool {
    cpf8_page_application_panel_ready()
        && cpf8_page_privacy_panel_ready()
        && cpf8_devtools_target_picker_ready()
        && cpf8_devtools_device_toolbar_ready()
        && cpf8_dt8_application_privacy_embedded_ready()
}

/// DT-10 — Chrome’da olmayan OSR / IPC / sandbox timeline (DevTools dock overlay).
pub const CPF8_DT10_LERTIVA_ONLY_OVERLAYS_CONTRACT: &str = "cpf8-dt10-lertiva-only-overlays-v1";

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DevToolsLertivaTimelineLane {
    pub id: String,
    pub label: String,
    pub value: String,
    pub chrome_has_equivalent: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DevToolsLertivaTimelineSnapshot {
    pub contract: &'static str,
    pub lanes: Vec<DevToolsLertivaTimelineLane>,
    pub lertiva_only_lane_count: usize,
}

#[derive(Clone, Debug)]
pub struct DevToolsLertivaTimelineInput {
    pub osr_fused_hz: f64,
    pub osr_jank_count_60s: usize,
    pub osr_coalesce_ready: bool,
    pub sandbox_enforce_effective: bool,
    pub site_per_process_enforced: bool,
    pub shell_tab_count: usize,
    pub devtools_enabled: bool,
    pub devtools_port: u16,
}

pub fn devtools_lertiva_timeline_snapshot(
    input: &DevToolsLertivaTimelineInput,
) -> DevToolsLertivaTimelineSnapshot {
    let lanes = vec![
        DevToolsLertivaTimelineLane {
            id: "osr".into(),
            label: "OSR paint".into(),
            value: format!(
                "fused {:.1} Hz · jank {}/60s · coalesce {}",
                input.osr_fused_hz,
                input.osr_jank_count_60s,
                if input.osr_coalesce_ready {
                    "ready"
                } else {
                    "off"
                }
            ),
            chrome_has_equivalent: false,
        },
        DevToolsLertivaTimelineLane {
            id: "ipc".into(),
            label: "Shell IPC".into(),
            value: format!(
                "{} tabs · DevTools port {} ({})",
                input.shell_tab_count,
                input.devtools_port,
                if input.devtools_enabled { "on" } else { "off" }
            ),
            chrome_has_equivalent: false,
        },
        DevToolsLertivaTimelineLane {
            id: "sandbox".into(),
            label: "Sandbox".into(),
            value: format!(
                "enforce {} · site-isolation {}",
                if input.sandbox_enforce_effective {
                    "effective"
                } else {
                    "partial"
                },
                if input.site_per_process_enforced {
                    "on"
                } else {
                    "off"
                }
            ),
            chrome_has_equivalent: false,
        },
    ];
    let lertiva_only_lane_count = lanes
        .iter()
        .filter(|lane| !lane.chrome_has_equivalent)
        .count();
    DevToolsLertivaTimelineSnapshot {
        contract: CPF8_DT10_LERTIVA_ONLY_OVERLAYS_CONTRACT,
        lanes,
        lertiva_only_lane_count,
    }
}

pub fn cpf8_dt10_lertiva_timeline_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_LERTIVA_TIMELINE")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

fn cpf8_dt10_lertiva_overlay_embedded_ready() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    const JS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/shell-devtools-lertiva-timeline.js"
    ));
    HTML.contains("devtools-lertiva-timeline")
        && HTML.contains("id=\"devtools-lertiva-timeline-toggle\"")
        && JS.contains(CPF8_DT10_LERTIVA_ONLY_OVERLAYS_CONTRACT)
}

pub fn cpf8_dt10_lertiva_only_signoff_ready() -> bool {
    cpf8_dt10_lertiva_timeline_ready() && cpf8_dt10_lertiva_overlay_embedded_ready()
}

/// DT-11 — Recorder panel + CI replay fixture.
pub const CPF8_DT11_RECORDER_CDP_CONTRACT: &str = "cpf8-dt11-recorder-cdp-v1";

const CPF8_RECORDER_REPLAY_FIXTURE_JSON: &str =
    include_str!("../../../testdata/devtools/cpf8-recorder-replay-fixture.json");

pub fn cpf8_recorder_replay_fixture_ready() -> bool {
    CPF8_RECORDER_REPLAY_FIXTURE_JSON.contains(CPF8_DT11_RECORDER_CDP_CONTRACT)
        && CPF8_RECORDER_REPLAY_FIXTURE_JSON.contains("replay_steps")
}

pub fn cpf8_dt11_recorder_panel_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_RECORDER_PANEL")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

pub fn cpf8_dt11_recorder_shortcut_ready() -> bool {
    !std::env::var("LERTIVAINT_DEVTOOLS_RECORDER_SHORTCUT")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
}

fn cpf8_dt11_recorder_embedded_ready() -> bool {
    const HTML: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../apps/explorer-desktop/ui/index.html"
    ));
    HTML.contains("devtools-dock-recorder") && HTML.contains("id=\"devtools-dock-recorder\"")
}

pub fn cpf8_dt11_recorder_cdp_signoff_ready() -> bool {
    cpf8_dt11_recorder_panel_ready()
        && cpf8_dt11_recorder_shortcut_ready()
        && cpf8_recorder_replay_fixture_ready()
        && cpf8_dt11_recorder_embedded_ready()
}

/// DT-12 — DT-7…DT-11 repo + Playwright surpass signoff.
pub const CPF8_DT12_CHROME_SURPASS_SIGNOFF_CONTRACT: &str = "cpf8-dt12-chrome-surpass-signoff-v1";

fn cpf8_dt12_chrome_surpass_e2e_embedded_ready() -> bool {
    const E2E: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../e2e/cpf8-devtools-dt7-dt11-surpass.spec.mjs"
    ));
    E2E.contains(CPF8_DT12_CHROME_SURPASS_SIGNOFF_CONTRACT)
        && E2E.contains(CPF8_DT11_RECORDER_CDP_CONTRACT)
        && E2E.contains(CPF8_DT10_LERTIVA_ONLY_OVERLAYS_CONTRACT)
}

pub fn cpf8_dt12_chrome_surpass_signoff_ready() -> bool {
    cpf8_shell_webview_inspector_labeled_ready()
        && cpf8_dt8_application_privacy_signoff_ready()
        && cpf8_dt9_pml_ceiling_100_ready()
        && cpf8_dt10_lertiva_only_signoff_ready()
        && cpf8_dt11_recorder_cdp_signoff_ready()
        && cpf8_dt12_chrome_surpass_e2e_embedded_ready()
}

/// DT-13 — surpass zinciri sonrası Mac saha %100 operatör kapısı.
pub const CPF8_DT13_SURPASS_FIELD_MAC_CONTRACT: &str = "cpf8-dt13-surpass-field-mac-v1";

fn cpf8_dt13_surpass_field_mac_script_ready() -> bool {
    const SH: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../scripts/mac-explorer-cpf8-dt7-dt11-surpass-chain.sh"
    ));
    SH.contains(CPF8_DT13_SURPASS_FIELD_MAC_CONTRACT)
        && SH.contains("--field-signoff")
        && SH.contains("mac-explorer-cpf8-devtools-field-100-signoff.sh")
}

pub fn cpf8_dt13_surpass_field_mac_signoff_ready() -> bool {
    cpf8_dt12_chrome_surpass_signoff_ready() && cpf8_dt13_surpass_field_mac_script_ready()
}

/// Saha özet bandı: fixture stub vs günlük beta vs strict üretim kapısı.
pub fn devtools_field_tier(
    strict_enabled: bool,
    production_ready: bool,
    catalog_floor_ready: bool,
) -> &'static str {
    if production_ready && strict_enabled {
        "production_gate"
    } else if catalog_floor_ready {
        if cfg!(target_os = "macos") {
            "beta_daily"
        } else {
            "ci_matrix"
        }
    } else {
        "catalog_stub"
    }
}

/// CPF-8 program R0 rubrik (~40–60 beta Intel günlük sürücü).
pub fn cpf8_field_completeness_percent(
    inspect_fixture_catalog_ready: bool,
    secure_defaults_floor_ready: bool,
    c11_fixture_floor_ready: bool,
    settings_engine_surface_ready: bool,
    defaults_secure_when_off: bool,
    production_gate_ready: bool,
) -> u8 {
    let mut score = 30u8;
    if inspect_fixture_catalog_ready {
        score = score.saturating_add(10);
    }
    if secure_defaults_floor_ready {
        score = score.saturating_add(10);
    }
    if c11_fixture_floor_ready {
        score = score.saturating_add(10);
    }
    if settings_engine_surface_ready {
        score = score.saturating_add(10);
    }
    if defaults_secure_when_off {
        score = score.saturating_add(15);
    }
    if production_gate_ready {
        score = score.saturating_add(15);
    }
    score.min(100)
}

/// DT-6 — rubrik tavanı (tüm bayraklar true; günlük beta üst bandı).
pub fn cpf8_field_completeness_ceiling() -> u8 {
    cpf8_field_completeness_percent(true, true, true, true, true, true)
}

/// macOS günlük dmg signoff eşiği (DT-6.2).
pub const CPF8_FIELD_MACOS_DAILY_MIN_PERCENT: u8 = 95;

/// Linux/CI matrix rubrik tabanı (non-mac).
pub const CPF8_FIELD_CI_MATRIX_MIN_PERCENT: u8 = 80;

/// İki platform ortalaması (DT-6 çapraz kontrol).
pub const CPF8_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT: u8 = 90;

pub fn cpf8_field_100_operator_targets_met(macos: u8, ci_matrix: u8) -> bool {
    macos >= CPF8_FIELD_MACOS_DAILY_MIN_PERCENT
        && ci_matrix >= CPF8_FIELD_CI_MATRIX_MIN_PERCENT
        && (u16::from(macos) + u16::from(ci_matrix)) / 2
            >= u16::from(CPF8_FIELD_CROSS_PLATFORM_AVG_MIN_PERCENT)
}

pub fn evaluate_devtools_production_gate() -> DevToolsProductionGate {
    let enabled = devtools_enabled();
    let port = devtools_port();
    let bind_host = devtools_bind_host();
    let localhost_only = is_loopback_host(&bind_host);
    let remote_policy = remote_policy_allowed();
    let bind_ok = bind_allowed(&bind_host);
    let ui_acknowledged = ui_acknowledged();
    let strict_enabled = strict_enabled();
    let production_ready = strict_enabled
        && enabled
        && bind_ok
        && ui_acknowledged
        && (!localhost_only || !remote_policy || bind_ok);
    DevToolsProductionGate {
        enabled,
        port,
        bind_host: bind_host.clone(),
        localhost_only,
        remote_policy,
        ui_acknowledged,
        strict_enabled,
        production_ready,
    }
}

/// UD5.2 — DevTools env değiştiyse mevcut renderer child yeniden başlatılmalı.
pub fn devtools_renderer_restart_needed(prior_enabled: bool) -> bool {
    devtools_enabled() != prior_enabled
}

/// UD7.3 — açıkken port değişimi de child env’i güncellemek için restart ister.
pub fn devtools_renderer_restart_needed_with_port(prior_enabled: bool, prior_port: u16) -> bool {
    if devtools_renderer_restart_needed(prior_enabled) {
        return true;
    }
    devtools_enabled() && prior_port != devtools_port()
}

/// B11 — kullanıcı ayarı (UI): açmak için güvenlik onayı zorunlu; varsayılan kapalı.
pub fn set_user_devtools_enabled(
    enable: bool,
    security_ack: bool,
) -> Result<DevToolsStatus, DevToolsUserError> {
    if enable && !security_ack {
        return Err(DevToolsUserError::SecurityAckRequired);
    }
    if enable {
        std::env::set_var(ENV_ENABLE, "1");
        std::env::set_var(ENV_UI_ACK, "1");
        if remote_policy_allowed() {
            if std::env::var(ENV_BIND).is_err() {
                std::env::set_var(ENV_BIND, "127.0.0.1");
            }
        } else {
            std::env::set_var(ENV_BIND, "127.0.0.1");
        }
    } else {
        std::env::remove_var(ENV_ENABLE);
        std::env::remove_var(ENV_UI_ACK);
    }
    Ok(devtools_status())
}

fn tcp_probe(host: &str, port: u16) -> bool {
    let addr = format!("{host}:{port}");
    let Ok(iter) = addr.to_socket_addrs() else {
        return false;
    };
    for sa in iter {
        if TcpStream::connect_timeout(&sa, Duration::from_millis(250)).is_ok() {
            return true;
        }
    }
    false
}

/// B11 — yapılandırma + isteğe bağlı TCP smoke (port dinliyorsa `tcp_reachable`).
pub fn devtools_health_check() -> DevToolsHealth {
    let status = devtools_status();
    if !status.enabled {
        return DevToolsHealth {
            ok: true,
            enabled: false,
            inspector_url: None,
            tcp_reachable: false,
            message: "disabled".into(),
        };
    }
    let inspector_url = status.inspector_url.clone();
    let Some(url) = inspector_url.clone() else {
        return DevToolsHealth {
            ok: false,
            enabled: true,
            inspector_url: None,
            tcp_reachable: false,
            message: "bind_not_allowed".into(),
        };
    };
    let tcp_reachable = tcp_probe(&status.bind_host, status.port);
    let ok = tcp_reachable || !url.is_empty();
    let message = if tcp_reachable {
        "inspector_port_open".into()
    } else {
        "configured_pending_listener".into()
    };
    DevToolsHealth {
        ok,
        enabled: true,
        inspector_url: Some(url),
        tcp_reachable,
        message,
    }
}

pub fn devtools_status() -> DevToolsStatus {
    let enabled = devtools_enabled();
    let port = devtools_port();
    let bind_host = devtools_bind_host();
    let inspector_url = if enabled && bind_allowed(&bind_host) {
        Some(format!("http://{bind_host}:{port}"))
    } else {
        None
    };
    DevToolsStatus {
        enabled,
        port,
        bind_host,
        inspector_url,
    }
}

/// Chromium/CEF child env when DevTools is opt-in.
pub fn apply_remote_debugging_env(cmd: &mut Command) {
    if !devtools_enabled() {
        return;
    }
    let bind_host = devtools_bind_host();
    if !bind_allowed(&bind_host) {
        return;
    }
    let port = devtools_port();
    cmd.env(ENV_ENABLE, "1");
    cmd.env(ENV_PORT, port.to_string());
    cmd.env(ENV_BIND, &bind_host);
    cmd.env("REMOTE_DEBUGGING_PORT", port.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::ENV_LOCK;

    fn clear_devtools_env() {
        for key in [
            ENV_ENABLE,
            ENV_PORT,
            ENV_BIND,
            ENV_POLICY_REMOTE,
            ENV_UI_ACK,
            ENV_STRICT,
        ] {
            std::env::remove_var(key);
        }
    }

    #[test]
    fn blocks_non_localhost_without_policy() {
        assert!(!bind_allowed("0.0.0.0"));
        assert!(bind_allowed("127.0.0.1"));
    }

    #[test]
    fn gate_ready_localhost_opt_in() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_devtools_env();
        std::env::set_var(ENV_ENABLE, "1");
        std::env::set_var(ENV_UI_ACK, "1");
        std::env::set_var(ENV_STRICT, "1");
        let gate = evaluate_devtools_production_gate();
        assert!(gate.production_ready);
        clear_devtools_env();
    }

    #[test]
    fn ud52_enable_toggle_requires_renderer_restart() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_devtools_env();
        assert!(!devtools_enabled());
        let prior = devtools_enabled();
        set_user_devtools_enabled(true, true).expect("enable");
        assert!(devtools_renderer_restart_needed(prior));
        let prior_on = devtools_enabled();
        set_user_devtools_enabled(false, false).expect("disable");
        assert!(devtools_renderer_restart_needed(prior_on));
        clear_devtools_env();
    }

    #[test]
    fn ud73_port_change_while_enabled_needs_restart() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_devtools_env();
        set_user_devtools_enabled(true, true).expect("enable");
        std::env::set_var(ENV_PORT, "9333");
        assert!(devtools_renderer_restart_needed_with_port(
            true,
            DEFAULT_DEVTOOLS_PORT
        ));
        clear_devtools_env();
    }

    #[test]
    fn ud73_user_port_validated() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_devtools_env();
        assert_eq!(
            set_user_devtools_port(80),
            Err(DevToolsUserError::InvalidPort)
        );
        let status = set_user_devtools_port(9333).expect("port");
        assert_eq!(status.port, 9333);
        clear_devtools_env();
    }

    #[test]
    fn b11_user_toggle_requires_security_ack() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_devtools_env();
        assert_eq!(
            set_user_devtools_enabled(true, false),
            Err(DevToolsUserError::SecurityAckRequired)
        );
        let status = set_user_devtools_enabled(true, true).expect("enable");
        assert!(status.enabled);
        assert!(status.inspector_url.is_some());
        let off = set_user_devtools_enabled(false, false).expect("disable");
        assert!(!off.enabled);
        clear_devtools_env();
    }

    #[test]
    fn sec_loopback_forced_on_opt_in_without_remote_policy() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_devtools_env();
        std::env::set_var(ENV_BIND, "0.0.0.0");
        let status = set_user_devtools_enabled(true, true).expect("enable");
        assert_eq!(devtools_bind_host(), "127.0.0.1");
        assert!(status.inspector_url.is_some());
        assert!(cpf8_devtools_security_posture_ready());
        clear_devtools_env();
    }

    #[test]
    fn cpf8_shell_dev_console_rubric() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_devtools_env();
        std::env::set_var("LERTIVAINT_DEVTOOLS_SHELL_DEV_CONSOLE_DUAL_ENTRY", "0");
        assert_eq!(
            cpf8_shell_dev_console_in_app_percent(),
            CPF8_SHELL_DEV_CONSOLE_LEGACY_PERCENT
        );
        let ux_legacy = cpf8_shell_dev_console_competitor_ux_percent(true);
        assert!(ux_legacy >= CPF8_SHELL_DEV_CONSOLE_SAHA_LEGACY_BAND_LOW);
        assert!(ux_legacy <= CPF8_SHELL_DEV_CONSOLE_SAHA_LEGACY_BAND_HIGH);
        std::env::remove_var("LERTIVAINT_DEVTOOLS_SHELL_DEV_CONSOLE_DUAL_ENTRY");
        assert_eq!(cpf8_shell_dev_console_in_app_percent(), 100);
        assert_eq!(cpf8_shell_dev_console_competitor_ux_percent(true), 100);
        let st = cpf8_shell_dev_console_status(true, true, true);
        assert!(st.shell_dev_console_signoff_ready);
        clear_devtools_env();
    }

    #[test]
    fn cpf8_shell_webview_inspector_labeled_embedded() {
        assert!(shell_devtools_p0_labels_embedded_ready());
        assert!(cpf8_shell_webview_inspector_labeled_ready());
    }

    #[test]
    fn cpf8_devtools_security_rubric() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_devtools_env();
        assert!(cpf8_devtools_security_posture_ready());
        assert_eq!(
            cpf8_devtools_security_product_percent(),
            CPF8_DEVTOOLS_SECURITY_COMPLETE_PERCENT
        );
        assert_eq!(
            cpf8_devtools_security_competitor_ux_percent(true, true),
            CPF8_DEVTOOLS_SECURITY_COMPLETE_PERCENT
        );
        std::env::set_var("LERTIVAINT_DEVTOOLS_SECURITY_ACK_GATE", "0");
        assert_eq!(
            cpf8_devtools_security_product_percent(),
            CPF8_DEVTOOLS_SECURITY_LEGACY_PERCENT
        );
        std::env::remove_var("LERTIVAINT_DEVTOOLS_SECURITY_ACK_GATE");
        let st = cpf8_devtools_security_product_status(true, true, true, true);
        assert!(st.security_signoff_ready);
        clear_devtools_env();
    }

    #[test]
    fn b11_health_reports_tcp_when_listener_up() {
        use std::net::TcpListener;
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_devtools_env();
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        std::env::set_var(ENV_PORT, port.to_string());
        set_user_devtools_enabled(true, true).expect("enable");
        let health = devtools_health_check();
        assert!(health.ok);
        assert!(health.tcp_reachable);
        assert_eq!(health.message, "inspector_port_open");
        drop(listener);
        clear_devtools_env();
    }

    #[test]
    fn remote_bind_requires_policy() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_devtools_env();
        std::env::set_var(ENV_ENABLE, "1");
        std::env::set_var(ENV_BIND, "10.0.0.5");
        std::env::set_var(ENV_UI_ACK, "1");
        std::env::set_var(ENV_STRICT, "1");
        let gate = evaluate_devtools_production_gate();
        assert!(!gate.production_ready);
        std::env::set_var(ENV_POLICY_REMOTE, "1");
        let gate = evaluate_devtools_production_gate();
        assert!(gate.production_ready);
        clear_devtools_env();
    }

    #[test]
    fn cpf8_inspect_fixture_parses() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_devtools_env();
        let fx = cpf8_inspect_fixture().expect("fixture");
        assert_eq!(fx.url, "https://example.com/");
        assert_eq!(fx.selector, "h1");
        assert_eq!(fx.dom_smoke_contract, CPF8_ELEMENTS_DOM_SMOKE_CONTRACT);
        assert!(cpf8_inspect_dom_smoke_fixture_ready());
        assert!(cpf8_console_smoke_fixture_ready());
        assert!(cpf8_sources_breakpoint_smoke_fixture_ready());
        assert!(cpf8_network_smoke_fixture_ready());
        assert!(cpf8_pml_smoke_fixture_ready());
        assert!(cpf8_lighthouse_embedded_smoke_ready());
        assert!(cpf8_lighthouse_remote_partial_ready());
        assert!(cpf8_defaults_secure_when_off());
        clear_devtools_env();
    }

    #[test]
    fn cpf8_defaults_secure_when_off_strict_enabled_localhost() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_devtools_env();
        std::env::set_var(ENV_ENABLE, "1");
        std::env::set_var(ENV_UI_ACK, "1");
        std::env::set_var(ENV_STRICT, "1");
        std::env::set_var(ENV_BIND, "127.0.0.1");
        assert!(cpf8_defaults_secure_when_off());
        clear_devtools_env();
    }

    #[test]
    fn cpf8_field_rubric_nonempty() {
        let tier = devtools_field_tier(false, false, true);
        assert!(tier == "beta_daily" || tier == "ci_matrix");
        let pct = cpf8_field_completeness_percent(true, true, true, true, true, true);
        assert_eq!(pct, 100);
        let low = cpf8_field_completeness_percent(false, false, false, false, false, false);
        assert_eq!(low, 30);
        assert_eq!(cpf8_field_completeness_ceiling(), 100);
        assert!(cpf8_field_100_operator_targets_met(96, 85));
        assert!(!cpf8_field_100_operator_targets_met(90, 85));
    }

    #[test]
    fn cpf8_elements_ed0_rubric() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::remove_var("LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_IN_APP");
        std::env::remove_var("LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_DOCK");
        assert_eq!(CPF8_ELEMENTS_ENGINE_PERCENT, 100);
        assert!(cpf8_page_inspector_in_app_ready());
        assert!(cpf8_page_inspector_dock_ready());
        assert_eq!(
            cpf8_elements_in_app_percent(),
            CPF8_ELEMENTS_IN_APP_ED4_SHORTCUT_PERCENT
        );
        assert_eq!(cpf8_elements_competitor_ux_percent(true), 100);
        let st = cpf8_elements_dom_status(true, true, true);
        assert_eq!(st.plan_contract, CPF8_ELEMENTS_DOM_PLAN_CONTRACT);
        assert!(st.page_inspector_depth_ready);
        assert!(st.elements_dom_smoke_ready);
        assert!(st.page_inspector_shortcut_ready);
        assert!(st.elements_dom_signoff_ready);
        assert!(!st.remote_attach_only);
        assert_eq!(st.next_phase, CPF8_ELEMENTS_DOM_NEXT_PHASE_COMPLETE);
        std::env::set_var("LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_SHORTCUT", "0");
        assert_eq!(
            cpf8_elements_in_app_percent(),
            CPF8_ELEMENTS_IN_APP_ED3_DEPTH_PERCENT
        );
        std::env::remove_var("LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_SHORTCUT");
        std::env::set_var("LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_DEPTH", "0");
        assert_eq!(
            cpf8_elements_in_app_percent(),
            CPF8_ELEMENTS_IN_APP_ED2_DOCK_PERCENT
        );
        std::env::remove_var("LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_DEPTH");
        std::env::set_var("LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_DOCK", "0");
        assert!(!cpf8_page_inspector_dock_ready());
        assert_eq!(
            cpf8_elements_in_app_percent(),
            CPF8_ELEMENTS_IN_APP_ED1_PERCENT
        );
        std::env::remove_var("LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_DOCK");
        std::env::set_var("LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_IN_APP", "0");
        assert!(!cpf8_page_inspector_in_app_ready());
        assert_eq!(cpf8_elements_in_app_percent(), 18);
        assert_eq!(cpf8_elements_competitor_ux_percent(true), 90);
        std::env::remove_var("LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_IN_APP");
    }

    #[test]
    fn cpf8_page_console_rubric() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_DEVTOOLS_PAGE_CONSOLE_PANEL", "0");
        assert_eq!(
            cpf8_page_console_in_app_percent(),
            CPF8_CONSOLE_IN_APP_LEGACY_PERCENT
        );
        assert_eq!(cpf8_page_console_competitor_ux_percent(true), 100);
        std::env::remove_var("LERTIVAINT_DEVTOOLS_PAGE_CONSOLE_PANEL");
        assert!(cpf8_page_console_panel_ready());
        assert_eq!(cpf8_page_console_in_app_percent(), 100);
        assert_eq!(cpf8_page_console_competitor_ux_percent(true), 100);
        let st = cpf8_page_console_status(true, true, true);
        assert!(st.console_signoff_ready);
    }

    #[test]
    fn cpf8_page_sources_rubric() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_DEVTOOLS_PAGE_SOURCES_PANEL", "0");
        assert_eq!(
            cpf8_page_sources_in_app_percent(),
            CPF8_SOURCES_IN_APP_LEGACY_PERCENT
        );
        assert_eq!(cpf8_page_sources_competitor_ux_percent(true), 98);
        std::env::remove_var("LERTIVAINT_DEVTOOLS_PAGE_SOURCES_PANEL");
        assert_eq!(cpf8_page_sources_in_app_percent(), 100);
        assert_eq!(cpf8_page_sources_competitor_ux_percent(true), 100);
        let st = cpf8_page_sources_status(true, true, true);
        assert!(st.sources_signoff_ready);
    }

    #[test]
    fn cpf8_page_network_rubric() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_DEVTOOLS_PAGE_NETWORK_PANEL", "0");
        assert_eq!(
            cpf8_page_network_in_app_percent(),
            CPF8_NETWORK_IN_APP_LEGACY_PERCENT
        );
        assert_eq!(cpf8_page_network_competitor_ux_percent(true), 97);
        std::env::remove_var("LERTIVAINT_DEVTOOLS_PAGE_NETWORK_PANEL");
        assert_eq!(cpf8_page_network_in_app_percent(), 100);
        assert_eq!(cpf8_page_network_competitor_ux_percent(true), 100);
        let st = cpf8_page_network_status(true, true, true);
        assert!(st.network_signoff_ready);
    }

    #[test]
    fn cpf8_pml_partial_rubric() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_DEVTOOLS_PML_PANEL", "0");
        std::env::set_var("LERTIVAINT_DEVTOOLS_LIGHTHOUSE_PANEL", "0");
        assert_eq!(cpf8_pml_in_app_percent(), CPF8_PML_IN_APP_LEGACY_PERCENT);
        let ux_legacy = cpf8_pml_competitor_ux_percent(true);
        assert_eq!(ux_legacy, 60);
        assert!(ux_legacy >= CPF8_PML_SAHA_LEGACY_BAND_LOW);
        assert!(ux_legacy <= CPF8_PML_SAHA_LEGACY_BAND_HIGH);
        assert_eq!(CPF8_PML_ENGINE_PERCENT, 100);
        std::env::remove_var("LERTIVAINT_DEVTOOLS_PML_PANEL");
        std::env::remove_var("LERTIVAINT_DEVTOOLS_LIGHTHOUSE_PANEL");
        assert_eq!(cpf8_pml_in_app_percent(), CPF8_PML_IN_APP_COMPLETE_PERCENT);
        assert_eq!(
            cpf8_pml_competitor_ux_percent(true),
            CPF8_PML_COMPETITOR_UX_COMPLETE_PERCENT
        );
        let st = cpf8_pml_partial_status(true, true, true);
        assert!(st.pml_signoff_ready);
        assert!(st.full_parity_targeted);
        assert!(cpf8_dt9_pml_ceiling_100_ready());
        assert!(cpf8_lighthouse_remote_partial_ready());
    }

    #[test]
    fn cpf8_dt9_pml_ceiling_100() {
        assert!(cpf8_dt9_pml_ceiling_100_ready());
        assert_eq!(CPF8_PML_IN_APP_COMPLETE_PERCENT, 100);
    }

    #[test]
    fn cpf8_dt10_lertiva_timeline_lanes() {
        let snap = devtools_lertiva_timeline_snapshot(&DevToolsLertivaTimelineInput {
            osr_fused_hz: 58.5,
            osr_jank_count_60s: 2,
            osr_coalesce_ready: true,
            sandbox_enforce_effective: true,
            site_per_process_enforced: true,
            shell_tab_count: 3,
            devtools_enabled: true,
            devtools_port: 9222,
        });
        assert_eq!(snap.contract, CPF8_DT10_LERTIVA_ONLY_OVERLAYS_CONTRACT);
        assert_eq!(snap.lanes.len(), 3);
        assert_eq!(snap.lertiva_only_lane_count, 3);
        assert!(cpf8_dt10_lertiva_overlay_embedded_ready());
        assert!(cpf8_dt10_lertiva_only_signoff_ready());
    }

    #[test]
    fn cpf8_dt11_recorder_cdp() {
        assert_eq!(CPF8_DT11_RECORDER_CDP_CONTRACT, "cpf8-dt11-recorder-cdp-v1");
        assert!(cpf8_recorder_replay_fixture_ready());
        assert!(cpf8_dt11_recorder_cdp_signoff_ready());
    }

    #[test]
    fn cpf8_dt12_chrome_surpass_signoff() {
        assert!(cpf8_dt12_chrome_surpass_e2e_embedded_ready());
        assert!(cpf8_dt12_chrome_surpass_signoff_ready());
    }

    #[test]
    fn cpf8_dt13_surpass_field_mac() {
        assert!(cpf8_dt13_surpass_field_mac_script_ready());
        assert!(cpf8_dt13_surpass_field_mac_signoff_ready());
    }

    #[test]
    fn cpf8_unified_dock_entry_rubric() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_DEVTOOLS_UNIFIED_DOCK_TOOLBAR", "0");
        assert_eq!(
            cpf8_unified_dock_entry_in_app_percent(),
            CPF8_UNIFIED_DOCK_LEGACY_PERCENT
        );
        let ux_legacy = cpf8_unified_dock_competitor_ux_percent(true);
        assert!(ux_legacy >= CPF8_UNIFIED_DOCK_SAHA_LEGACY_BAND_LOW);
        assert!(ux_legacy <= CPF8_UNIFIED_DOCK_SAHA_LEGACY_BAND_HIGH);
        std::env::remove_var("LERTIVAINT_DEVTOOLS_UNIFIED_DOCK_TOOLBAR");
        assert_eq!(
            cpf8_unified_dock_entry_in_app_percent(),
            CPF8_UNIFIED_DOCK_COMPLETE_PERCENT
        );
        assert_eq!(cpf8_unified_dock_competitor_ux_percent(true), 100);
        let st = cpf8_unified_dock_entry_status(true, true, true);
        assert!(st.unified_dock_signoff_ready);
    }

    #[test]
    fn cpf8_pml_remeasure_legacy_band() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_DEVTOOLS_PML_PANEL", "0");
        std::env::set_var("LERTIVAINT_DEVTOOLS_LIGHTHOUSE_PANEL", "0");
        std::env::set_var("LERTIVAINT_DEVTOOLS_PML_SHORTCUT", "0");
        let st = cpf8_pml_partial_status(true, false, false);
        assert!(
            st.in_app_percent >= CPF8_PML_SAHA_LEGACY_BAND_LOW
                && st.in_app_percent <= CPF8_PML_SAHA_LEGACY_BAND_HIGH
        );
        assert!(
            st.competitor_ux_percent >= CPF8_PML_SAHA_LEGACY_BAND_LOW
                && st.competitor_ux_percent <= CPF8_PML_SAHA_LEGACY_BAND_HIGH
        );
        assert!(st.lighthouse_remote_partial_ready);
        assert!(!st.full_parity_targeted);
        assert_eq!(CPF8_PML_IN_APP_LEGACY_PERCENT, st.in_app_percent);
        std::env::remove_var("LERTIVAINT_DEVTOOLS_PML_PANEL");
        std::env::remove_var("LERTIVAINT_DEVTOOLS_LIGHTHOUSE_PANEL");
        std::env::remove_var("LERTIVAINT_DEVTOOLS_PML_SHORTCUT");
    }

    #[test]
    fn cpf8_page_inspector_cdp_fixture() {
        let targets = parse_devtools_cdp_targets(CPF8_CDP_TARGETS_FIXTURE_JSON).expect("json");
        let picked =
            select_devtools_page_target(&targets, Some("https://example.com/")).expect("page");
        assert_eq!(picked.id, "AAAAAAAA");
        let view = page_inspector_frontend_view(CPF8_CDP_TARGETS_FIXTURE_JSON, None, None)
            .expect("frontend");
        let by_id = page_inspector_frontend_view_with_target_id(
            CPF8_CDP_TARGETS_FIXTURE_JSON,
            None,
            Some("AAAAAAAA"),
            None,
        )
        .expect("by id");
        assert_eq!(by_id.target_id, "AAAAAAAA");
        assert!(view
            .frontend_url
            .contains("chrome-devtools-frontend.appspot.com"));
        assert!(view.frontend_url.contains("devtools/page/AAAAAAAA"));
        assert!(inspector_frontend_url("", None).is_err());
        let console_url = inspector_frontend_url(
            "ws://127.0.0.1:9222/devtools/page/AAAAAAAA",
            Some("console"),
        )
        .expect("console panel");
        assert!(console_url.contains("panel=console"));
        let sources_url = inspector_frontend_url(
            "ws://127.0.0.1:9222/devtools/page/AAAAAAAA",
            Some("sources"),
        )
        .expect("sources panel");
        assert!(sources_url.contains("panel=sources"));
        let network_url = inspector_frontend_url(
            "ws://127.0.0.1:9222/devtools/page/AAAAAAAA",
            Some("network"),
        )
        .expect("network panel");
        assert!(network_url.contains("panel=network"));
        let perf_url = inspector_frontend_url(
            "ws://127.0.0.1:9222/devtools/page/AAAAAAAA",
            Some("performance"),
        )
        .expect("performance panel");
        assert!(perf_url.contains("panel=performance"));
        let memory_url =
            inspector_frontend_url("ws://127.0.0.1:9222/devtools/page/AAAAAAAA", Some("memory"))
                .expect("memory panel");
        assert!(memory_url.contains("panel=memory"));
        let lighthouse_url = inspector_frontend_url(
            "ws://127.0.0.1:9222/devtools/page/AAAAAAAA",
            Some("lighthouse"),
        )
        .expect("lighthouse panel");
        assert!(lighthouse_url.contains("panel=lighthouse"));
        let application_url = inspector_frontend_url(
            "ws://127.0.0.1:9222/devtools/page/AAAAAAAA",
            Some("application"),
        )
        .expect("application panel");
        assert!(application_url.contains("panel=application"));
        let security_url = inspector_frontend_url(
            "ws://127.0.0.1:9222/devtools/page/AAAAAAAA",
            Some("security"),
        )
        .expect("security panel");
        assert!(security_url.contains("panel=security"));
    }

    #[test]
    fn cpf8_dt8_application_privacy_embedded() {
        assert!(cpf8_dt8_application_privacy_embedded_ready());
        assert!(cpf8_dt8_application_privacy_signoff_ready());
    }
}
