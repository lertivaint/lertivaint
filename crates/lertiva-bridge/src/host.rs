//! Spawns `explorer-renderer` and exchanges IPC (one subprocess per site, Faz 2.5 spike).

use crate::osr_fd_gateway::OsrFdGateway;
use crate::transport::{read_frame, write_frame};
use lertiva_core::ipc_codec::decode_json;
use lertiva_core::process_model::{ProcessSupervisor, SiteKey};
use lertiva_core::sandbox::{sandbox_enforcement_enabled, SitePerProcessStatus};
use lertiva_core::{BrowserError, IpcEnvelope, IpcPayload, ProcessRole};
use lertiva_net::{parse_url, Url};
use std::collections::HashMap;
use std::io::BufReader;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OsrViewportHint {
    pub width_dip: u32,
    pub height_dip: u32,
    pub device_scale: f32,
}

/// Shell DPR 0 veya eksik geldiğinde üretim varsayılanı (Retina macOS).
pub fn effective_osr_device_scale(scale: f32) -> f32 {
    if scale >= 1.0 {
        scale.min(3.0)
    } else {
        default_osr_device_scale()
    }
}

fn default_osr_device_scale() -> f32 {
    #[cfg(target_os = "macos")]
    {
        2.0
    }
    #[cfg(not(target_os = "macos"))]
    {
        1.0
    }
}

#[derive(Clone, Debug)]
pub struct RendererHostConfig {
    pub renderer_bin: PathBuf,
}

/// UD1.2 — bundle yanındaki `explorer-renderer`, sonra geliştirici `target/debug`.
pub fn resolve_renderer_bin() -> PathBuf {
    // Embedded macOS: spawn stage launcher (full CEF env) → exec Renderer.app Mach-O.
    // `resolve_macos_cef_renderer_executable` remains the CEF browser Mach-O path.
    #[cfg(target_os = "macos")]
    if let Some(launcher) = crate::macos_cef_bundle::resolve_macos_bundled_renderer_launcher() {
        return launcher;
    }
    #[cfg(target_os = "macos")]
    if let Some(exec) = crate::macos_cef_bundle::resolve_macos_cef_renderer_executable() {
        return exec;
    }
    if let Ok(p) = std::env::var("LERTIVAINT_RENDERER_BIN") {
        let path = PathBuf::from(&p);
        if path.is_file() {
            return path;
        }
    }
    if let Some(root) = crate::macos_cef_bundle::resolve_macos_cef_bundle_root() {
        if let Some(manifest) = crate::macos_cef_bundle::load_macos_cef_bundle_manifest() {
            if let Some(rel) = &manifest.explorer_renderer_relative {
                let candidate = root.join(rel.trim_start_matches('/'));
                if candidate.is_file() {
                    return candidate;
                }
            }
        }
        let bundled = root.join("bin/explorer-renderer");
        if bundled.is_file() {
            return bundled;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            #[cfg(windows)]
            let names = ["explorer-renderer.exe"];
            #[cfg(not(windows))]
            let names = ["explorer-renderer"];
            for name in names {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    return candidate;
                }
            }
        }
    }
    PathBuf::from("target/debug/explorer-renderer")
}

impl Default for RendererHostConfig {
    fn default() -> Self {
        Self {
            renderer_bin: resolve_renderer_bin(),
        }
    }
}

struct RendererChild {
    #[allow(dead_code)]
    child: Child,
    stdin: ChildStdin,
    reader: Arc<Mutex<BufReader<std::process::ChildStdout>>>,
}

/// Browser-side supervisor: logical site map + subprocess per site.
pub struct RendererHost {
    config: RendererHostConfig,
    supervisor: ProcessSupervisor,
    children: HashMap<SiteKey, RendererChild>,
    /// Site child başına CEF yüzeyinde son commit alan sekme (aynı origin çok sekme).
    site_cef_live_tab: HashMap<SiteKey, u32>,
    fd_gateway: Option<OsrFdGateway>,
    osr_viewport: OsrViewportHint,
}

impl RendererHost {
    pub fn new(config: RendererHostConfig) -> Self {
        let fd_gateway = OsrFdGateway::try_start().ok().flatten();
        Self {
            config,
            supervisor: ProcessSupervisor::new(),
            children: HashMap::new(),
            site_cef_live_tab: HashMap::new(),
            fd_gateway,
            osr_viewport: OsrViewportHint::default(),
        }
    }

    /// Sekme kapanınca canlı CEF eşlemesini düşür (aynı site kardeş sekme sonraki activate'te navigate eder).
    pub fn clear_cef_live_tab_for_tab_id(&mut self, tab_id: u32) {
        self.site_cef_live_tab.retain(|_, live| *live != tab_id);
    }

    /// CEF subprocess bu `tab_id` belgesini mi boyuyor? (aynı `SiteKey` kardeş sekmeler için).
    pub fn cef_displays_tab(&self, tab_id: u32, raw_url: &str) -> bool {
        let Ok(url) = parse_url(raw_url) else {
            return false;
        };
        let site = SiteKey::from_host(&url.host);
        self.site_cef_live_tab.get(&site).copied() == Some(tab_id)
    }

    fn mark_cef_live_tab(&mut self, site: &SiteKey, tab_id: u32) {
        self.site_cef_live_tab.insert(site.clone(), tab_id);
    }

    /// Integration / explorer-desktop sign-off hook (not a public product API).
    #[doc(hidden)]
    pub fn mark_cef_live_tab_for_test(&mut self, site: &SiteKey, tab_id: u32) {
        self.mark_cef_live_tab(site, tab_id);
    }

    pub fn with_defaults() -> Self {
        Self::new(RendererHostConfig::default())
    }

    pub fn set_osr_viewport(&mut self, width_dip: u32, height_dip: u32, device_scale: f32) {
        if width_dip == 0 || height_dip == 0 {
            return;
        }
        let next = OsrViewportHint {
            width_dip,
            height_dip,
            device_scale: if device_scale >= 1.0 {
                device_scale.min(3.0)
            } else {
                effective_osr_device_scale(self.osr_viewport.device_scale)
            },
        };
        if self.osr_viewport == next {
            return;
        }
        self.osr_viewport = next;
    }

    fn osr_viewport_fields(&self) -> (u32, u32, f32) {
        let mut v = self.osr_viewport;
        let scale = effective_osr_device_scale(v.device_scale);
        if v.width_dip == 0 || v.height_dip == 0 {
            let (dw, dh, _) = lertiva_core::osr_shm::view_dims_from_env();
            if v.width_dip == 0 {
                v.width_dip = dw;
            }
            if v.height_dip == 0 {
                v.height_dip = dh;
            }
        }
        (v.width_dip, v.height_dip, scale)
    }

    pub fn process_count(&self) -> usize {
        self.supervisor.process_count()
    }

    /// Site renderer child hâlâ yaşıyor mu (SIGSEGV / cef_initialize fail sonrası stale LVOS yok sayılır).
    pub fn site_renderer_child_live(&mut self, raw_url: &str) -> bool {
        let Ok(url) = parse_url(raw_url) else {
            return false;
        };
        let site = SiteKey::from_host(&url.host);
        let Some(child) = self.children.get_mut(&site) else {
            return false;
        };
        child.child.try_wait().ok().flatten().is_none()
    }

    pub fn site_per_process_status(&self) -> SitePerProcessStatus {
        SitePerProcessStatus::from_counts(
            sandbox_enforcement_enabled(),
            self.supervisor.process_count(),
        )
    }

    /// Navigate via out-of-process renderer; blocks until `navigation_committed` or error.
    /// IPC death recovery: one full navigate retry after evicting the site child (not a raw
    /// `write_frame` retry — that would desync the NDJSON protocol).
    pub fn navigate_tab(
        &mut self,
        tab_id: u32,
        raw_url: &str,
    ) -> Result<NavigationResult, BridgeError> {
        let url = parse_url(raw_url).map_err(BridgeError::Net)?;
        let site = SiteKey::from_host(&url.host);
        const CEF_COLD_NAV_ATTEMPTS: u32 = 3;
        let mut last = None;
        for attempt in 0..CEF_COLD_NAV_ATTEMPTS {
            match self.navigate_tab_once(tab_id, &url, &site) {
                Ok(nav) => {
                    self.mark_cef_live_tab(&site, tab_id);
                    return Ok(nav);
                }
                Err(e) if is_renderer_ipc_dead(&e) && attempt + 1 < CEF_COLD_NAV_ATTEMPTS => {
                    self.log_child_exit_if_trace(&site, "navigate");
                    self.evict_child_for_site(&site);
                    last = Some(e);
                    let backoff_ms = 200_u64.saturating_mul(u64::from(attempt + 1));
                    std::thread::sleep(std::time::Duration::from_millis(backoff_ms));
                }
                Err(e) => return Err(e),
            }
        }
        Err(last.unwrap_or(BridgeError::NoReply))
    }

    fn navigate_tab_once(
        &mut self,
        tab_id: u32,
        url: &Url,
        site: &SiteKey,
    ) -> Result<NavigationResult, BridgeError> {
        let _rid = self.supervisor.ensure_renderer_for_site(site);
        let (vw, vh, scale) = self.osr_viewport_fields();
        let child = self.ensure_child_for_site(site)?;
        let msg = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::Navigate {
                tab_id,
                url: url.to_string(),
                view_width_dip: vw,
                view_height_dip: vh,
                device_scale: scale,
            },
        };
        write_frame(&mut child.stdin, &msg).map_err(BridgeError::Core)?;
        let mut result = self.read_until_committed(site, tab_id)?;
        if result.osr_full_fd_sent {
            if let Some(ref gw) = self.fd_gateway {
                if let Some(path) = gw.take_path_for_tab(tab_id) {
                    result.osr_full_shm_path = Some(path);
                }
            }
        }
        Ok(result)
    }

    /// UD1.5 — OSR girdisini renderer’a ilet.
    pub fn send_osr_input(
        &mut self,
        tab_id: u32,
        raw_url: &str,
        kind: &str,
        x_permille: u16,
        y_permille: u16,
        key: Option<&str>,
    ) -> Result<InputAckResult, BridgeError> {
        let url = parse_url(raw_url).map_err(BridgeError::Net)?;
        let site = SiteKey::from_host(&url.host);
        self.ensure_renderer_warm_for_osr_input(tab_id, raw_url, &site);
        let ack = self.send_osr_input_once(&site, tab_id, kind, x_permille, y_permille, key)?;
        if !osr_input_ack_needs_live_host(&ack) {
            return Ok(ack);
        }
        if renderer_host_trace_enabled() {
            eprintln!("[lertiva-bridge] osr_input rewarm tab={tab_id} site={site:?} url={raw_url}");
        }
        let _ = self.navigate_tab(tab_id, raw_url);
        let retry = self.send_osr_input_once(&site, tab_id, kind, x_permille, y_permille, key)?;
        if !osr_input_ack_needs_live_host(&retry) {
            return Ok(retry);
        }
        self.evict_child_for_site(&site);
        self.navigate_tab(tab_id, raw_url)?;
        self.send_osr_input_once(&site, tab_id, kind, x_permille, y_permille, key)
    }

    fn send_osr_input_once(
        &mut self,
        site: &SiteKey,
        tab_id: u32,
        kind: &str,
        x_permille: u16,
        y_permille: u16,
        key: Option<&str>,
    ) -> Result<InputAckResult, BridgeError> {
        let child = self.ensure_child_for_site(site)?;
        let msg = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::OsrInput {
                tab_id,
                kind: kind.to_string(),
                x_permille,
                y_permille,
                key: key.map(String::from),
            },
        };
        write_frame(&mut child.stdin, &msg).map_err(BridgeError::Core)?;
        self.read_until_input_ack(site, tab_id)
    }

    fn ensure_renderer_warm_for_osr_input(&mut self, tab_id: u32, raw_url: &str, site: &SiteKey) {
        if !self.children.contains_key(site) {
            let _ = self.navigate_tab(tab_id, raw_url);
            return;
        }
        if self.site_renderer_child_exited(site) {
            self.evict_child_for_site(site);
            let _ = self.navigate_tab(tab_id, raw_url);
        }
    }

    fn site_renderer_child_exited(&mut self, site: &SiteKey) -> bool {
        let Some(child) = self.children.get_mut(site) else {
            return false;
        };
        child.child.try_wait().ok().flatten().is_some()
    }

    /// UD1.4 — aynı URL ile message-loop + yeniden boya.
    /// S3 — in-page find via renderer subprocess.
    /// S4 — push tab zoom to renderer (CEF `SetZoomLevel` hedefi).
    pub fn set_zoom_tab(
        &mut self,
        tab_id: u32,
        raw_url: &str,
        zoom_factor: f32,
    ) -> Result<ZoomLevelAckResult, BridgeError> {
        let url = parse_url(raw_url).map_err(BridgeError::Net)?;
        let site = SiteKey::from_host(&url.host);
        let child = self.ensure_child_for_site(&site)?;
        let msg = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::SetZoomLevel {
                tab_id,
                zoom_factor,
            },
        };
        write_frame(&mut child.stdin, &msg).map_err(BridgeError::Core)?;
        self.read_until_zoom_ack(&site, tab_id)
    }

    pub fn find_in_page_tab(
        &mut self,
        tab_id: u32,
        raw_url: &str,
        query: &str,
        forward: bool,
        match_case: bool,
    ) -> Result<FindInPageResult, BridgeError> {
        let url = parse_url(raw_url).map_err(BridgeError::Net)?;
        let site = SiteKey::from_host(&url.host);
        let _rid = self.supervisor.ensure_renderer_for_site(&site);
        let child = self.ensure_child_for_site(&site)?;
        let msg = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::FindInPage {
                tab_id,
                query: query.to_string(),
                forward,
                match_case,
            },
        };
        write_frame(&mut child.stdin, &msg).map_err(BridgeError::Core)?;
        self.read_until_find_result(&site, tab_id)
    }

    pub fn paint_tick_tab(
        &mut self,
        tab_id: u32,
        raw_url: &str,
    ) -> Result<NavigationResult, BridgeError> {
        let url = parse_url(raw_url).map_err(BridgeError::Net)?;
        let site = SiteKey::from_host(&url.host);
        match self.paint_tick_tab_once(tab_id, &site) {
            Err(BridgeError::PaintTickSkipped) => Err(BridgeError::PaintTickSkipped),
            Err(e) if is_renderer_ipc_dead(&e) => {
                self.log_child_exit_if_trace(&site, "paint_tick");
                self.evict_child_for_site(&site);
                Err(BridgeError::PaintTickSkipped)
            }
            other => other,
        }
    }

    fn paint_tick_tab_once(
        &mut self,
        tab_id: u32,
        site: &SiteKey,
    ) -> Result<NavigationResult, BridgeError> {
        let _rid = self.supervisor.ensure_renderer_for_site(site);
        // Paint tick must not spawn a fresh renderer — Navigate registers tab state first.
        if !self.children.contains_key(site) {
            return Err(BridgeError::PaintTickSkipped);
        }
        if self.site_cef_live_tab.get(site).copied() != Some(tab_id) {
            return Err(BridgeError::PaintTickNeedsNavigate);
        }
        if let Some(child) = self.children.get_mut(site) {
            if child
                .child
                .try_wait()
                .map_err(|_| BridgeError::SpawnFailed)?
                .is_some()
            {
                self.children.remove(site);
                return Err(BridgeError::PaintTickSkipped);
            }
        }
        let (vw, vh, scale) = self.osr_viewport_fields();
        let child = self
            .children
            .get_mut(site)
            .ok_or(BridgeError::SpawnFailed)?;
        let msg = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::PaintTick {
                tab_id,
                view_width_dip: vw,
                view_height_dip: vh,
                device_scale: scale,
            },
        };
        write_frame(&mut child.stdin, &msg).map_err(BridgeError::Core)?;
        let mut result = self.read_until_committed(site, tab_id)?;
        if result.osr_full_fd_sent {
            if let Some(ref gw) = self.fd_gateway {
                if let Some(path) = gw.take_path_for_tab(tab_id) {
                    result.osr_full_shm_path = Some(path);
                }
            }
        }
        self.mark_cef_live_tab(site, tab_id);
        Ok(result)
    }

    /// UD5.2 — DevTools veya üretim env değişince child süreçleri öldür; sonraki navigate yeniden spawn eder.
    pub fn restart_all_renderers(&mut self) {
        self.shutdown_all();
    }

    pub fn shutdown_all(&mut self) {
        for (_, mut child) in self.children.drain() {
            let shutdown = IpcEnvelope {
                version: IpcEnvelope::PROTOCOL_VERSION,
                from: ProcessRole::Browser,
                payload: IpcPayload::Shutdown,
            };
            let _ = write_frame(&mut child.stdin, &shutdown);
            let _ = child.child.kill();
            let _ = child.child.wait();
        }
    }

    fn ensure_child_for_site(&mut self, site: &SiteKey) -> Result<&mut RendererChild, BridgeError> {
        if !self.children.contains_key(site) {
            let fd_sock = self.fd_gateway.as_ref().map(|g| g.socket_path.as_path());
            let child = spawn_renderer(&self.config, fd_sock, site)?;
            self.children.insert(site.clone(), child);
        }
        self.children.get_mut(site).ok_or(BridgeError::SpawnFailed)
    }

    fn evict_child_for_site(&mut self, site: &SiteKey) {
        self.site_cef_live_tab.remove(site);
        if let Some(mut child) = self.children.remove(site) {
            let shutdown = IpcEnvelope {
                version: IpcEnvelope::PROTOCOL_VERSION,
                from: ProcessRole::Browser,
                payload: IpcPayload::Shutdown,
            };
            let _ = write_frame(&mut child.stdin, &shutdown);
            let _ = child.child.kill();
            let _ = child.child.wait();
        }
    }

    fn log_child_exit_if_trace(&mut self, site: &SiteKey, op: &str) {
        if !renderer_host_trace_enabled() {
            return;
        }
        if let Some(child) = self.children.get_mut(site) {
            if let Ok(Some(status)) = child.child.try_wait() {
                eprintln!(
                    "[lertiva-bridge] renderer ipc dead during {op} site={site:?} status={status}"
                );
            } else {
                eprintln!("[lertiva-bridge] renderer ipc dead during {op} site={site:?}");
            }
        }
    }

    fn read_until_zoom_ack(
        &mut self,
        site: &SiteKey,
        tab_id: u32,
    ) -> Result<ZoomLevelAckResult, BridgeError> {
        let child = self.children.get(site).ok_or(BridgeError::SpawnFailed)?;
        let mut guard = child.reader.lock().map_err(|_| BridgeError::SpawnFailed)?;
        loop {
            match read_frame(&mut *guard)? {
                Some(env) => {
                    if let IpcPayload::ZoomLevelAck {
                        tab_id: got,
                        zoom_factor,
                        applied,
                    } = env.payload
                    {
                        if got == tab_id {
                            return Ok(ZoomLevelAckResult {
                                zoom_factor,
                                applied,
                            });
                        }
                    }
                }
                None => return Err(BridgeError::NoReply),
            }
        }
    }

    fn read_until_find_result(
        &mut self,
        site: &SiteKey,
        tab_id: u32,
    ) -> Result<FindInPageResult, BridgeError> {
        let child = self.children.get(site).ok_or(BridgeError::SpawnFailed)?;
        let mut guard = child.reader.lock().map_err(|_| BridgeError::SpawnFailed)?;
        loop {
            match read_frame(&mut *guard)? {
                Some(env) => {
                    if let IpcPayload::FindInPageResult {
                        tab_id: got,
                        query,
                        match_count,
                        active_match,
                        final_update,
                    } = env.payload
                    {
                        if got == tab_id {
                            return Ok(FindInPageResult {
                                query,
                                match_count,
                                active_match,
                                final_update,
                            });
                        }
                    }
                }
                None => return Err(BridgeError::NoReply),
            }
        }
    }

    fn read_until_input_ack(
        &mut self,
        site: &SiteKey,
        tab_id: u32,
    ) -> Result<InputAckResult, BridgeError> {
        let child = self.children.get(site).ok_or(BridgeError::SpawnFailed)?;
        let mut guard = child.reader.lock().map_err(|_| BridgeError::SpawnFailed)?;
        loop {
            match read_frame(&mut *guard)? {
                Some(env) => {
                    if let IpcPayload::InputAck {
                        tab_id: got,
                        accepted,
                        echo,
                    } = &env.payload
                    {
                        if *got == tab_id {
                            return Ok(InputAckResult {
                                accepted: *accepted,
                                echo: echo.clone(),
                            });
                        }
                    }
                }
                None => return Err(BridgeError::NoReply),
            }
        }
    }

    fn read_until_committed(
        &mut self,
        site: &SiteKey,
        tab_id: u32,
    ) -> Result<NavigationResult, BridgeError> {
        let child = self.children.get(site).ok_or(BridgeError::SpawnFailed)?;
        let reader = Arc::clone(&child.reader);
        let timeout = Duration::from_millis(bridge_ipc_read_timeout_ms());
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let result = (|| -> Result<NavigationResult, BridgeError> {
                let mut guard = reader.lock().map_err(|_| BridgeError::SpawnFailed)?;
                loop {
                    match read_frame(&mut *guard)? {
                        Some(env) => {
                            if let IpcPayload::NavigationCommitted { tab_id: got, .. } =
                                &env.payload
                            {
                                if *got == tab_id {
                                    if let Some(result) = navigation_from_payload(env.payload) {
                                        return Ok(result);
                                    }
                                }
                            }
                        }
                        None => return Err(BridgeError::NoReply),
                    }
                }
            })();
            let _ = tx.send(result);
        });
        match rx.recv_timeout(timeout) {
            Ok(result) => result,
            Err(RecvTimeoutError::Timeout) => Err(BridgeError::IpcTimedOut),
            Err(RecvTimeoutError::Disconnected) => Err(BridgeError::SpawnFailed),
        }
    }
}

fn bridge_ipc_read_timeout_ms() -> u64 {
    std::env::var("LERTIVAINT_BRIDGE_IPC_READ_TIMEOUT_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .or_else(|| {
            std::env::var("LERTIVAINT_CEF_OSR_TIMEOUT_MS")
                .ok()
                .and_then(|v| v.parse().ok())
                .map(|cef_ms: u64| cef_ms.saturating_add(30_000))
        })
        .unwrap_or(120_000)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InputAckResult {
    pub accepted: bool,
    pub echo: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FindInPageResult {
    pub query: String,
    pub match_count: u32,
    pub active_match: u32,
    pub final_update: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ZoomLevelAckResult {
    pub zoom_factor: f32,
    pub applied: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NavigationResult {
    pub url: String,
    pub title: String,
    pub renderer_id: u32,
    pub paint_backend: String,
    pub cef_api_hash: Option<i32>,
    pub frame_width: u32,
    pub frame_height: u32,
    pub osr_pixel_format: String,
    pub osr_byte_len: u64,
    pub osr_checksum_hex: String,
    pub osr_preview_width: u32,
    pub osr_preview_height: u32,
    pub osr_preview_bgra_base64: String,
    pub osr_full_shm_path: Option<String>,
    pub osr_full_fd_sent: bool,
    pub osr_dma_buf_hint: Option<String>,
    pub osr_cef_accelerated_stub: bool,
    pub osr_accelerated_fd: Option<i32>,
    pub zoom_factor: f32,
    pub osr_view_width_dip: u32,
    pub osr_view_height_dip: u32,
    pub osr_device_scale: f32,
}

fn navigation_from_payload(payload: IpcPayload) -> Option<NavigationResult> {
    let IpcPayload::NavigationCommitted {
        url,
        title,
        renderer_id,
        paint_backend,
        cef_api_hash,
        frame_width,
        frame_height,
        osr_pixel_format,
        osr_byte_len,
        osr_checksum_hex,
        osr_preview_width,
        osr_preview_height,
        osr_preview_bgra_base64,
        osr_full_shm_path,
        osr_full_fd_sent,
        osr_dma_buf_hint,
        osr_cef_accelerated_stub,
        osr_accelerated_fd,
        zoom_factor,
        osr_view_width_dip,
        osr_view_height_dip,
        osr_device_scale,
        ..
    } = payload
    else {
        return None;
    };
    Some(NavigationResult {
        url,
        title,
        renderer_id,
        paint_backend,
        cef_api_hash,
        frame_width,
        frame_height,
        osr_pixel_format,
        osr_byte_len,
        osr_checksum_hex,
        osr_preview_width,
        osr_preview_height,
        osr_preview_bgra_base64,
        osr_full_shm_path,
        osr_full_fd_sent,
        osr_dma_buf_hint,
        osr_cef_accelerated_stub,
        osr_accelerated_fd,
        zoom_factor,
        osr_view_width_dip,
        osr_view_height_dip,
        osr_device_scale,
    })
}

fn renderer_host_trace_enabled() -> bool {
    std::env::var("LERTIVAINT_EXPLORER_TRACE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

fn is_renderer_ipc_dead(err: &BridgeError) -> bool {
    match err {
        BridgeError::NoReply | BridgeError::IpcTimedOut => true,
        BridgeError::Core(BrowserError::Codec { message }) => {
            message.contains("Broken pipe")
                || message.contains("broken pipe")
                || message.contains("Unexpected EOF")
        }
        _ => false,
    }
}

/// Cached OSR boya (repaint_cached) shim’de canlı `g_browser` olmadan da devam edebilir.
pub(crate) fn osr_input_ack_needs_live_host(ack: &InputAckResult) -> bool {
    if ack.accepted {
        return false;
    }
    ack.echo.as_deref().is_some_and(|e| {
        e.contains("no live browser host") || e.contains("call lertiva_cef_osr_init first")
    })
}

#[derive(Debug, thiserror::Error)]
pub enum BridgeError {
    #[error(transparent)]
    Core(#[from] BrowserError),
    #[error(transparent)]
    Net(#[from] lertiva_net::ParseError),
    #[error("failed to spawn renderer subprocess")]
    SpawnFailed,
    #[error("renderer exited without navigation_committed")]
    NoReply,
    #[error("renderer ipc read timed out waiting for navigation_committed")]
    IpcTimedOut,
    #[error("paint tick skipped (no live renderer session)")]
    PaintTickSkipped,
    #[error("paint tick needs navigate (same-site sibling tab)")]
    PaintTickNeedsNavigate,
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn same_site_paint_tick_needs_navigate(live_tab: Option<u32>, tab_id: u32) -> bool {
    live_tab != Some(tab_id)
}

/// Paylaşılan `…/cef` kilidi yüzünden ikinci site child’ında `cef_initialize` düşmesin.
fn cef_user_data_dir_for_site(site: &SiteKey) -> Option<PathBuf> {
    if std::env::var("LERTIVAINT_CEF_USER_DATA").is_ok() {
        return None;
    }
    let home = std::env::var_os("HOME")?;
    #[cfg(target_os = "macos")]
    let base = PathBuf::from(home).join("Library/Application Support/lertivaint/cef-sites");
    #[cfg(not(target_os = "macos"))]
    let base = PathBuf::from(home).join(".local/share/lertivaint/cef-sites");
    Some(base.join(site_cef_profile_slug(&site.0)))
}

/// macOS günlük sürücü: `~/Library/Application Support/lertivaint/cef-sites/<slug>`.
pub fn site_cef_user_data_dir_for_host(host: &str) -> Option<PathBuf> {
    if std::env::var("LERTIVAINT_CEF_USER_DATA").is_ok() {
        return None;
    }
    let home = std::env::var_os("HOME")?;
    #[cfg(target_os = "macos")]
    let base = PathBuf::from(home).join("Library/Application Support/lertivaint/cef-sites");
    #[cfg(not(target_os = "macos"))]
    let base = PathBuf::from(home).join(".local/share/lertivaint/cef-sites");
    Some(base.join(site_cef_profile_slug(host)))
}

/// Bozuk site profili (`cef_initialize failed`, kilit) — child yeniden spawn öncesi.
pub fn remove_site_cef_user_data_for_url(raw_url: &str) -> bool {
    let Ok(url) = parse_url(raw_url) else {
        return false;
    };
    let Some(dir) = site_cef_user_data_dir_for_host(&url.host) else {
        return false;
    };
    match std::fs::remove_dir_all(&dir) {
        Ok(()) => {
            eprintln!(
                "[lertiva-bridge] removed site cef profile {}",
                dir.display()
            );
            true
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
        Err(e) => {
            eprintln!(
                "[lertiva-bridge] site cef profile remove failed {}: {e}",
                dir.display()
            );
            false
        }
    }
}

pub(crate) fn site_cef_profile_slug(host: &str) -> String {
    let mut slug = String::with_capacity(host.len());
    for ch in host.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '.' {
            slug.push(ch);
        } else {
            slug.push('_');
        }
    }
    if slug.is_empty() {
        slug.push_str("default");
    }
    if slug.len() > 96 {
        slug.truncate(96);
    }
    slug
}

fn spawn_renderer(
    config: &RendererHostConfig,
    fd_sock: Option<&std::path::Path>,
    site: &SiteKey,
) -> Result<RendererChild, BridgeError> {
    let mut cmd = Command::new(&config.renderer_bin);
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    if let Some(sock) = fd_sock {
        cmd.env(
            "LERTIVAINT_OSR_FD_SOCK",
            sock.to_string_lossy().into_owned(),
        );
    }
    if let Some(user_data) = cef_user_data_dir_for_site(site) {
        let _ = std::fs::create_dir_all(&user_data);
        cmd.env(
            "LERTIVAINT_CEF_USER_DATA",
            user_data.to_string_lossy().into_owned(),
        );
    }
    crate::renderer_env::apply_production_renderer_env(&mut cmd);
    crate::renderer_env::apply_sandbox_renderer_env(&mut cmd);
    #[cfg(target_os = "macos")]
    if let Some(root) = crate::macos_cef_bundle::resolve_macos_cef_bundle_root() {
        if root
            .join(crate::macos_cef_bundle::manifest_file_name())
            .is_file()
        {
            cmd.current_dir(&root);
        }
    }
    let mut child = cmd.spawn().map_err(|e| {
        eprintln!(
            "[explorer-renderer] spawn failed path={} err={e}",
            config.renderer_bin.display()
        );
        BridgeError::SpawnFailed
    })?;
    let stdin = child.stdin.take().ok_or(BridgeError::SpawnFailed)?;
    let stdout = child.stdout.take().ok_or(BridgeError::SpawnFailed)?;
    Ok(RendererChild {
        child,
        stdin,
        reader: Arc::new(Mutex::new(BufReader::new(stdout))),
    })
}

/// In-memory navigate (dev / CI without subprocess).
#[allow(dead_code)]
pub fn navigate_in_memory(tab_id: u32, url: &str) -> Result<NavigationResult, BridgeError> {
    let msg = IpcEnvelope {
        version: IpcEnvelope::PROTOCOL_VERSION,
        from: ProcessRole::Browser,
        payload: IpcPayload::Navigate {
            tab_id,
            url: url.to_string(),
            view_width_dip: 0,
            view_height_dip: 0,
            device_scale: 0.0,
        },
    };
    let bytes = lertiva_core::ipc_codec::encode_json(&msg).map_err(BridgeError::Core)?;
    let replies =
        lertiva_renderer::handle_envelope(&decode_json(&bytes).map_err(BridgeError::Core)?)
            .map_err(BridgeError::Core)?;
    for reply in replies {
        if let Some(result) = navigation_from_payload(reply.payload) {
            return Ok(result);
        }
    }
    Err(BridgeError::NoReply)
}

#[allow(dead_code)] // in-memory helpers for product/CI tests
pub fn osr_input_in_memory(
    tab_id: u32,
    kind: &str,
    x_permille: u16,
    y_permille: u16,
    key: Option<&str>,
) -> Result<InputAckResult, BridgeError> {
    let msg = IpcEnvelope {
        version: IpcEnvelope::PROTOCOL_VERSION,
        from: ProcessRole::Browser,
        payload: IpcPayload::OsrInput {
            tab_id,
            kind: kind.to_string(),
            x_permille,
            y_permille,
            key: key.map(String::from),
        },
    };
    let bytes = lertiva_core::ipc_codec::encode_json(&msg).map_err(BridgeError::Core)?;
    let replies =
        lertiva_renderer::handle_envelope(&decode_json(&bytes).map_err(BridgeError::Core)?)
            .map_err(BridgeError::Core)?;
    for reply in replies {
        if let IpcPayload::InputAck { accepted, echo, .. } = reply.payload {
            return Ok(InputAckResult { accepted, echo });
        }
    }
    Err(BridgeError::NoReply)
}

#[allow(dead_code)]
pub fn set_zoom_in_memory(
    tab_id: u32,
    url: &str,
    zoom_factor: f32,
) -> Result<ZoomLevelAckResult, BridgeError> {
    let _ = navigate_in_memory(tab_id, url)?;
    let msg = IpcEnvelope {
        version: IpcEnvelope::PROTOCOL_VERSION,
        from: ProcessRole::Browser,
        payload: IpcPayload::SetZoomLevel {
            tab_id,
            zoom_factor,
        },
    };
    let bytes = lertiva_core::ipc_codec::encode_json(&msg).map_err(BridgeError::Core)?;
    let replies =
        lertiva_renderer::handle_envelope(&decode_json(&bytes).map_err(BridgeError::Core)?)
            .map_err(BridgeError::Core)?;
    for reply in replies {
        if let IpcPayload::ZoomLevelAck {
            zoom_factor,
            applied,
            ..
        } = reply.payload
        {
            return Ok(ZoomLevelAckResult {
                zoom_factor,
                applied,
            });
        }
    }
    Err(BridgeError::NoReply)
}

pub fn find_in_page_in_memory(
    tab_id: u32,
    url: &str,
    query: &str,
    forward: bool,
    match_case: bool,
) -> Result<FindInPageResult, BridgeError> {
    let _ = navigate_in_memory(tab_id, url)?;
    let msg = IpcEnvelope {
        version: IpcEnvelope::PROTOCOL_VERSION,
        from: ProcessRole::Browser,
        payload: IpcPayload::FindInPage {
            tab_id,
            query: query.to_string(),
            forward,
            match_case,
        },
    };
    let bytes = lertiva_core::ipc_codec::encode_json(&msg).map_err(BridgeError::Core)?;
    let replies =
        lertiva_renderer::handle_envelope(&decode_json(&bytes).map_err(BridgeError::Core)?)
            .map_err(BridgeError::Core)?;
    for reply in replies {
        if let IpcPayload::FindInPageResult {
            query,
            match_count,
            active_match,
            final_update,
            ..
        } = reply.payload
        {
            return Ok(FindInPageResult {
                query,
                match_count,
                active_match,
                final_update,
            });
        }
    }
    Err(BridgeError::NoReply)
}

/// In-memory renderer paint tick (`ud14_paint_tick_in_memory_roundtrip` + wave-3 verify).
#[cfg_attr(not(test), expect(dead_code))]
pub fn paint_tick_in_memory(tab_id: u32) -> Result<NavigationResult, BridgeError> {
    let msg = IpcEnvelope {
        version: IpcEnvelope::PROTOCOL_VERSION,
        from: ProcessRole::Browser,
        payload: IpcPayload::PaintTick {
            tab_id,
            view_width_dip: 0,
            view_height_dip: 0,
            device_scale: 0.0,
        },
    };
    let bytes = lertiva_core::ipc_codec::encode_json(&msg).map_err(BridgeError::Core)?;
    let replies =
        lertiva_renderer::handle_envelope(&decode_json(&bytes).map_err(BridgeError::Core)?)
            .map_err(BridgeError::Core)?;
    for reply in replies {
        if let Some(result) = navigation_from_payload(reply.payload) {
            return Ok(result);
        }
    }
    Err(BridgeError::NoReply)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_osr_viewport_coalesces_duplicate() {
        let mut host = RendererHost::with_defaults();
        host.set_osr_viewport(1200, 627, 2.0);
        host.set_osr_viewport(1200, 627, 2.0);
        let (w, h, s) = host.osr_viewport_fields();
        assert_eq!(w, 1200);
        assert_eq!(h, 627);
        assert!((s - 2.0).abs() < f32::EPSILON);
    }

    #[test]
    fn in_memory_navigate_example() {
        let r = navigate_in_memory(1, "https://example.com/").unwrap();
        assert!(
            r.title == "Example Domain" || r.title == "example.com",
            "title={}",
            r.title
        );
        assert!(r.url.starts_with("https://"));
    }

    #[test]
    fn ud15_osr_input_in_memory() {
        let ack = osr_input_in_memory(3, "key_down", 0, 0, Some("Enter")).unwrap();
        assert!(ack.accepted);
        assert!(ack.echo.as_deref().is_some_and(|s| s.contains("Enter")));
    }

    #[test]
    fn site_cef_profile_slug_sanitizes_host() {
        assert_eq!(site_cef_profile_slug("www.google.com"), "www.google.com");
        assert_eq!(site_cef_profile_slug("a/b:c"), "a_b_c");
        assert_eq!(site_cef_profile_slug(""), "default");
    }

    #[test]
    fn ipc_timed_out_counts_as_dead_renderer() {
        assert!(is_renderer_ipc_dead(&BridgeError::IpcTimedOut));
    }

    #[test]
    fn bridge_ipc_read_timeout_defaults_sane() {
        let _lock = crate::test_sts_env::BRIDGE_ENV_LOCK.lock().unwrap();
        std::env::remove_var("LERTIVAINT_BRIDGE_IPC_READ_TIMEOUT_MS");
        std::env::remove_var("LERTIVAINT_CEF_OSR_TIMEOUT_MS");
        assert_eq!(bridge_ipc_read_timeout_ms(), 120_000);
    }

    #[test]
    fn osr_input_ack_needs_live_host_detects_shim_reject() {
        let ack = InputAckResult {
            accepted: false,
            echo: Some("pointer_up@429,60|shim_reject:CEF shim: no live browser host".into()),
        };
        assert!(osr_input_ack_needs_live_host(&ack));
        let ok = InputAckResult {
            accepted: true,
            echo: Some("pointer_down@500,350".into()),
        };
        assert!(!osr_input_ack_needs_live_host(&ok));
    }

    #[test]
    fn ud14_paint_tick_in_memory_roundtrip() {
        let _ = navigate_in_memory(7, "https://example.com/");
        let a = paint_tick_in_memory(7).unwrap();
        let b = paint_tick_in_memory(7).unwrap();
        if a.osr_checksum_hex != "error" {
            assert_ne!(a.osr_checksum_hex, b.osr_checksum_hex);
        }
    }

    #[test]
    fn s4_set_zoom_in_memory_scales_frame() {
        set_zoom_in_memory(12, "https://example.com/", 1.5).unwrap();
        let nav = navigate_in_memory(12, "https://example.com/").unwrap();
        assert!((nav.zoom_factor - 1.5).abs() < f32::EPSILON);
        assert_eq!(nav.frame_width, 1200);
        assert_eq!(nav.frame_height, 900);
    }

    #[test]
    fn s3_find_in_page_in_memory() {
        let first =
            find_in_page_in_memory(11, "https://example.com/", "example", true, false).unwrap();
        assert!(first.match_count >= 3);
        assert_eq!(first.active_match, 1);
        let second =
            find_in_page_in_memory(11, "https://example.com/", "example", true, false).unwrap();
        assert_eq!(second.active_match, 2);
    }

    #[test]
    fn ud1_renderer_bin_resolves_without_panic() {
        let path = resolve_renderer_bin();
        assert!(!path.as_os_str().is_empty());
    }

    #[test]
    fn paint_tick_skipped_without_live_child() {
        let mut host = RendererHost::with_defaults();
        let err = host.paint_tick_tab(1, "https://example.com/").unwrap_err();
        assert!(matches!(err, BridgeError::PaintTickSkipped));
    }

    #[test]
    fn same_site_paint_tick_needs_navigate_when_sibling_live() {
        assert!(same_site_paint_tick_needs_navigate(Some(2), 1));
        assert!(!same_site_paint_tick_needs_navigate(Some(1), 1));
        assert!(same_site_paint_tick_needs_navigate(None, 1));
    }

    #[test]
    fn clear_cef_live_tab_for_tab_id_drops_mapping() {
        let mut host = RendererHost::with_defaults();
        let site = SiteKey::from_host("example.com");
        host.mark_cef_live_tab_for_test(&site, 2);
        assert!(host.cef_displays_tab(2, "https://example.com/"));
        host.clear_cef_live_tab_for_tab_id(2);
        assert!(!host.cef_displays_tab(2, "https://example.com/"));
    }

    #[test]
    fn cef_displays_tab_tracks_site_live_tab() {
        let mut host = RendererHost::with_defaults();
        assert!(!host.cef_displays_tab(1, "https://example.com/a"));
        let site = SiteKey::from_host("example.com");
        host.mark_cef_live_tab(&site, 2);
        assert!(!host.cef_displays_tab(1, "https://example.com/a"));
        assert!(host.cef_displays_tab(2, "https://example.com/b"));
    }

    #[test]
    fn ud52_restart_all_clears_children() {
        let mut host = RendererHost::with_defaults();
        assert_eq!(host.process_count(), 0);
        host.restart_all_renderers();
        assert_eq!(host.process_count(), 0);
    }

    #[test]
    fn site_renderer_child_live_false_without_child() {
        let mut host = RendererHost::with_defaults();
        assert!(!host.site_renderer_child_live("https://example.com/"));
    }

    #[test]
    fn site_cef_user_data_dir_slug_matches_spawn_env() {
        assert_eq!(site_cef_profile_slug("duckduckgo.com"), "duckduckgo.com");
        let spawned = site_cef_user_data_dir_for_host("duckduckgo.com").expect("path");
        assert!(spawned.to_string_lossy().contains("duckduckgo.com"));
    }

    #[test]
    fn site_per_process_status_tracks_supervisor() {
        let host = RendererHost::with_defaults();
        let st = host.site_per_process_status();
        assert_eq!(st.active_site_slots, 0);
    }

    #[test]
    fn subprocess_navigate_roundtrip() {
        let path = std::env::var("LERTIVAINT_RENDERER_BIN").unwrap_or_else(|_| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/debug/explorer-renderer")
                .into_os_string()
                .into_string()
                .unwrap()
        });
        if !PathBuf::from(&path).is_file() {
            eprintln!("skip subprocess test: missing {path}");
            return;
        }
        let mut host = RendererHost::new(RendererHostConfig {
            renderer_bin: PathBuf::from(path),
        });
        let r = host.navigate_tab(2, "https://example.org/").unwrap();
        assert!(
            r.title == "Example Organization" || r.title == "example.org",
            "unexpected title: {:?}",
            r.title
        );
        assert_eq!(host.process_count(), 1);
        let _ = host.navigate_tab(3, "https://other.example/");
        assert_eq!(host.process_count(), 2);
        host.shutdown_all();
    }

    #[test]
    fn effective_osr_device_scale_clamps_and_defaults() {
        assert_eq!(effective_osr_device_scale(2.5), 2.5);
        assert_eq!(effective_osr_device_scale(4.0), 3.0);
        assert_eq!(
            effective_osr_device_scale(0.0),
            effective_osr_device_scale(-1.0)
        );
        #[cfg(target_os = "macos")]
        assert_eq!(effective_osr_device_scale(0.0), 2.0);
        #[cfg(not(target_os = "macos"))]
        assert_eq!(effective_osr_device_scale(0.0), 1.0);
    }
}
