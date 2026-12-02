//! Spawns `explorer-renderer` and exchanges IPC (one subprocess per site, Faz 2.5 spike).

use crate::osr_fd_gateway::OsrFdGateway;
use crate::transport::{read_frame, write_frame};
use lertiva_core::ipc_codec::decode_json;
use lertiva_core::process_model::{ProcessSupervisor, RendererProcessState, SiteKey};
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

    pub fn clear_cef_live_tab_for_tab_id(&mut self, tab_id: u32) {
        self.site_cef_live_tab.retain(|_, live| *live != tab_id);
    }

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
        let id = self.supervisor.ensure_renderer_for_site(site);
        let (vw, vh, scale) = self.osr_viewport_fields();
        let child = self.ensure_child_for_site(site)?;
        if let Err(error) = self.supervisor.mark_running(id) {
            if renderer_host_trace_enabled() {
                eprintln!("[lertiva-bridge] renderer lifecycle mark_running failed: {error}");
            }
        }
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
            payload: IpcPayload::SetZoomLevel { tab_id, zoom_factor },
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
            payload: IpcPayload::FindInPage { tab_id, query: query.to_string(), forward, match_case },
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
        if !self.children.contains_key(site) {
            return Err(BridgeError::PaintTickSkipped);
        }
        if self.site_cef_live_tab.get(site).copied() != Some(tab_id) {
            return Err(BridgeError::PaintTickNeedsNavigate);
        }
        if let Some(child) = self.children.get_mut(site) {
            if child.child.try_wait().map_err(|_| BridgeError::SpawnFailed)?.is_some() {
                self.children.remove(site);
                if let Some(id) = self.supervisor.renderer_for_site(site) {
                    let _ = self.supervisor.mark_failed(id);
                }
                return Err(BridgeError::PaintTickSkipped);
            }
        }
        let (vw, vh, scale) = self.osr_viewport_fields();
        let child = self.children.get_mut(site).ok_or(BridgeError::SpawnFailed)?;
        let msg = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::PaintTick { tab_id, view_width_dip: vw, view_height_dip: vh, device_scale: scale },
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

    pub fn restart_all_renderers(&mut self) {
        self.shutdown_all();
    }

    pub fn shutdown_all(&mut self) {
        let sites: Vec<SiteKey> = self.children.keys().cloned().collect();
        for site in &sites {
            if let Some(id) = self.supervisor.renderer_for_site(site) {
                let _ = self.supervisor.begin_stopping(id);
            }
        }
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
        for site in &sites {
            if let Some(id) = self.supervisor.renderer_for_site(site) {
                let _ = self.supervisor.mark_stopped(id);
            }
        }
        self.site_cef_live_tab.clear();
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
        if let Some(id) = self.supervisor.renderer_for_site(site) {
            let _ = self.supervisor.mark_failed(id);
        }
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
                eprintln!("[lertiva-bridge] renderer ipc dead during {op} site={site:?} status={status}");
            } else {
                eprintln!("[lertiva-bridge] renderer ipc dead during {op} site={site:?}");
            }
        }
    }

    #[cfg(test)]
    pub fn renderer_state_for_site(&self, raw_url: &str) -> Option<RendererProcessState> {
        let url = parse_url(raw_url).ok()?;
        let site = SiteKey::from_host(&url.host);
        let id = self.supervisor.renderer_for_site(&site)?;
        self.supervisor.renderer_state(id)
    }

    fn read_until_zoom_ack(&mut self, site: &SiteKey, tab_id: u32) -> Result<ZoomLevelAckResult, BridgeError> {
        let child = self.children.get(site).ok_or(BridgeError::SpawnFailed)?;
        let mut guard = child.reader.lock().map_err(|_| BridgeError::SpawnFailed)?;
        loop {
            match read_frame(&mut *guard)? {
                Some(env) => {
                    if let IpcPayload::ZoomLevelAck { tab_id: got, zoom_factor, applied } = env.payload {
                        if got == tab_id {
                            return Ok(ZoomLevelAckResult { zoom_factor, applied });
                        }
                    }
                }
                None => return Err(BridgeError::NoReply),
            }
        }
    }

    fn read_until_find_result(&mut self, site: &SiteKey, tab_id: u32) -> Result<FindInPageResult, BridgeError> {
        let child = self.children.get(site).ok_or(BridgeError::SpawnFailed)?;
        let mut guard = child.reader.lock().map_err(|_| BridgeError::SpawnFailed)?;
        loop {
            match read_frame(&mut *guard)? {
                Some(env) => {
                    if let IpcPayload::FindInPageResult { tab_id: got, query, match_count, active_match, final_update } = env.payload {
                        if got == tab_id {
                            return Ok(FindInPageResult { query, match_count, active_match, final_update });
                        }
                    }
                }
                None => return Err(BridgeError::NoReply),
            }
        }
    }

    fn read_until_input_ack(&mut self, site: &SiteKey, tab_id: u32) -> Result<InputAckResult, BridgeError> {
        let child = self.children.get(site).ok_or(BridgeError::SpawnFailed)?;
        let mut guard = child.reader.lock().map_err(|_| BridgeError::SpawnFailed)?;
        loop {
            match read_frame(&mut *guard)? {
                Some(env) => {
                    if let IpcPayload::InputAck { tab_id: got, accepted, echo } = &env.payload {
                        if *got == tab_id {
                            return Ok(InputAckResult { accepted: *accepted, echo: echo.clone() });
                        }
                    }
                }
                None => return Err(BridgeError::NoReply),
            }
        }
    }

    fn read_until_committed(&mut self, site: &SiteKey, tab_id: u32) -> Result<NavigationResult, BridgeError> {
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
                            if let IpcPayload::NavigationCommitted { tab_id: got, .. } = &env.payload {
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
