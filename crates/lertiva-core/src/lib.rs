//! Lertivaint Explorer — trusted browser process contracts.

use std::fmt;

pub mod distribution;
pub mod ipc_codec;
pub mod osr_dmabuf;
pub mod osr_e2e_metrics;
pub mod osr_fd;
pub mod osr_fd_memfd;
pub mod osr_macos;
pub mod osr_production;
pub mod osr_shm;
pub mod osr_windows;

pub mod competitor_parity;
pub mod devtools;
pub mod linux_seccomp;
pub mod macos_seatbelt;
pub mod perf_budget;
pub mod process_model;
pub mod sandbox;
pub mod sdl;
#[cfg(test)]
mod test_util;
pub mod web_compat;
pub mod windows_sandbox;

/// Privilege boundary for multi-process browser architecture.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessRole {
    Browser,
    Network,
    Gpu,
    Renderer,
}

impl fmt::Display for ProcessRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Browser => "browser",
            Self::Network => "network",
            Self::Gpu => "gpu",
            Self::Renderer => "renderer",
        };
        write!(f, "{name}")
    }
}

/// Versioned envelope for cross-process messages (schema evolves via `version`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IpcEnvelope {
    pub version: u16,
    pub from: ProcessRole,
    pub payload: IpcPayload,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)] // NavigationCommitted carries OSR preview + paths
pub enum IpcPayload {
    Ping {
        nonce: u64,
    },
    Pong {
        nonce: u64,
    },
    /// Browser → renderer: load URL in a tab slot.
    Navigate {
        tab_id: u32,
        url: String,
        /// Shell content area width (CSS px); 0 = renderer env default.
        #[serde(default)]
        view_width_dip: u32,
        #[serde(default)]
        view_height_dip: u32,
        #[serde(default)]
        device_scale: f32,
    },
    /// UD1.4 — browser → renderer: message-loop + yeniden boya (aynı URL).
    PaintTick {
        tab_id: u32,
        #[serde(default)]
        view_width_dip: u32,
        #[serde(default)]
        view_height_dip: u32,
        #[serde(default)]
        device_scale: f32,
    },
    /// UD1.5 — browser → renderer: OSR fare / klavye (normalize 0..1).
    OsrInput {
        tab_id: u32,
        kind: String,
        /// 0..=1000 normalize X (UD1.5).
        #[serde(default)]
        x_permille: u16,
        /// 0..=1000 normalize Y (UD1.5).
        #[serde(default)]
        y_permille: u16,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        key: Option<String>,
    },
    /// Renderer → browser: girdi kabul edildi.
    InputAck {
        tab_id: u32,
        accepted: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        echo: Option<String>,
    },
    /// Renderer → browser: navigation finished (mock until CEF).
    NavigationCommitted {
        tab_id: u32,
        url: String,
        title: String,
        renderer_id: u32,
        /// e.g. `mock`, `cef-dlopen`, `mock-unavailable-cef`
        paint_backend: String,
        /// Set when CEF `cef_api_hash` probe succeeds.
        #[serde(default)]
        cef_api_hash: Option<i32>,
        /// Mock/CEF paint surface (message-loop tick sonrası).
        frame_width: u32,
        frame_height: u32,
        /// OSR stub (gerçek BGRA buffer sonraki faz).
        osr_pixel_format: String,
        osr_byte_len: u64,
        osr_checksum_hex: String,
        osr_preview_width: u32,
        osr_preview_height: u32,
        osr_preview_bgra_base64: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        osr_full_shm_path: Option<String>,
        /// Renderer sent full BGRA via memfd + SCM_RIGHTS (browser materializes to shm path).
        #[serde(default)]
        osr_full_fd_sent: bool,
        /// DRM PRIME / GPU texture staging hint (`LERTIVAINT_OSR_DMABUF=1`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        osr_dma_buf_hint: Option<String>,
        /// CEF accelerated paint dma-buf path (stand-in until shim fd IPC).
        #[serde(default)]
        osr_cef_accelerated_stub: bool,
        /// Renderer-local fd hint from CEF shim accelerated paint (dup in browser via SCM optional).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        osr_accelerated_fd: Option<i32>,
        /// S4 — aktif zoom (shell ile senkron).
        #[serde(default = "default_zoom_factor_one")]
        zoom_factor: f32,
        /// Shell viewport used for this paint (DIP); 0 when unknown.
        #[serde(default)]
        osr_view_width_dip: u32,
        #[serde(default)]
        osr_view_height_dip: u32,
        /// Device scale applied with viewport (1..=3).
        #[serde(default)]
        osr_device_scale: f32,
    },
    /// S3 — browser → renderer: in-page find (CEF / mock document).
    FindInPage {
        tab_id: u32,
        query: String,
        /// `true` = next match, `false` = previous (same query).
        forward: bool,
        #[serde(default)]
        match_case: bool,
    },
    /// S3 — renderer → browser: find result for UI.
    FindInPageResult {
        tab_id: u32,
        query: String,
        match_count: u32,
        /// 1-based index; `0` when `match_count == 0`.
        active_match: u32,
        #[serde(default)]
        final_update: bool,
    },
    /// S4 — browser → renderer: sekme zoom (CEF `SetZoomLevel` bağlanacak).
    SetZoomLevel {
        tab_id: u32,
        zoom_factor: f32,
    },
    /// S4 — renderer → browser: zoom uygulandı.
    ZoomLevelAck {
        tab_id: u32,
        zoom_factor: f32,
        applied: bool,
    },
    Shutdown,
}

fn default_zoom_factor_one() -> f32 {
    1.0
}

impl IpcEnvelope {
    pub const PROTOCOL_VERSION: u16 = 1;
    /// Lowest envelope version accepted on the wire (v1+).
    pub const MIN_PROTOCOL_VERSION: u16 = 1;

    /// Whether `version` is supported without migration (E1 — protocol gate).
    pub fn protocol_version_supported(version: u16) -> bool {
        (Self::MIN_PROTOCOL_VERSION..=Self::PROTOCOL_VERSION).contains(&version)
    }

    pub fn ping(from: ProcessRole, nonce: u64) -> Self {
        Self {
            version: Self::PROTOCOL_VERSION,
            from,
            payload: IpcPayload::Ping { nonce },
        }
    }

    pub fn validate_version(&self) -> Result<(), BrowserError> {
        if !Self::protocol_version_supported(self.version) {
            return Err(BrowserError::UnsupportedProtocol {
                got: self.version,
                expected: Self::PROTOCOL_VERSION,
            });
        }
        Ok(())
    }

    /// Future minor bumps: normalize in-process before validate (v1 no-op).
    pub fn migrate_toward_latest(&mut self) -> bool {
        if self.version < Self::MIN_PROTOCOL_VERSION {
            return false;
        }
        if self.version < Self::PROTOCOL_VERSION {
            self.version = Self::PROTOCOL_VERSION;
            return true;
        }
        false
    }
}

#[derive(Debug, thiserror::Error)]
pub enum BrowserError {
    #[error("unsupported IPC protocol version {got}, expected {expected}")]
    UnsupportedProtocol { got: u16, expected: u16 },
    #[error("IPC codec error: {message}")]
    Codec { message: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_pong_nonce_roundtrip() {
        let ping = IpcEnvelope::ping(ProcessRole::Browser, 42);
        ping.validate_version().unwrap();
        assert!(matches!(ping.payload, IpcPayload::Ping { nonce: 42 }));
    }

    #[test]
    fn rejects_unknown_protocol_version() {
        let bad = IpcEnvelope {
            version: 999,
            from: ProcessRole::Renderer,
            payload: IpcPayload::Shutdown,
        };
        assert!(bad.validate_version().is_err());
    }
}
