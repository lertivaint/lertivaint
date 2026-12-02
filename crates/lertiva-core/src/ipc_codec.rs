//! JSON codec for IPC envelopes (ADR-002).

use crate::{BrowserError, IpcEnvelope, IpcPayload, ProcessRole};

/// Maximum size accepted for an IPC JSON frame.
/// Oversized frames are rejected before JSON parsing.
pub const MAX_IPC_JSON_BYTES: usize = 16 * 1024 * 1024;
const MAX_IPC_URL_BYTES: usize = 2 * 1024 * 1024;
const MAX_VIEWPORT_DIMENSION: u32 = 16_384;

pub fn encode_json(envelope: &IpcEnvelope) -> Result<Vec<u8>, BrowserError> {
    envelope.validate_version()?;
    validate_role_payload(envelope)?;
    validate_payload(envelope)?;

    let bytes = serde_json::to_vec(envelope).map_err(|e| BrowserError::Codec {
        message: e.to_string(),
    })?;
    if bytes.len() > MAX_IPC_JSON_BYTES {
        return Err(codec_error(format!(
            "IPC JSON frame is {} bytes; maximum is {MAX_IPC_JSON_BYTES}",
            bytes.len()
        )));
    }
    Ok(bytes)
}

pub fn decode_json(bytes: &[u8]) -> Result<IpcEnvelope, BrowserError> {
    if bytes.len() > MAX_IPC_JSON_BYTES {
        return Err(codec_error(format!(
            "IPC JSON frame is {} bytes; maximum is {MAX_IPC_JSON_BYTES}",
            bytes.len()
        )));
    }

    let envelope: IpcEnvelope = serde_json::from_slice(bytes).map_err(|e| BrowserError::Codec {
        message: e.to_string(),
    })?;
    envelope.validate_version()?;
    validate_role_payload(&envelope)?;
    validate_payload(&envelope)?;
    Ok(envelope)
}

fn codec_error(message: String) -> BrowserError {
    BrowserError::Codec { message }
}

/// Enforce the direction contract at the trust boundary.
fn validate_role_payload(envelope: &IpcEnvelope) -> Result<(), BrowserError> {
    let allowed = match &envelope.payload {
        IpcPayload::Ping { .. } | IpcPayload::Pong { .. } => true,
        IpcPayload::Navigate { .. }
        | IpcPayload::PaintTick { .. }
        | IpcPayload::OsrInput { .. }
        | IpcPayload::FindInPage { .. }
        | IpcPayload::SetZoomLevel { .. }
        | IpcPayload::Shutdown => envelope.from == ProcessRole::Browser,
        IpcPayload::InputAck { .. }
        | IpcPayload::NavigationCommitted { .. }
        | IpcPayload::FindInPageResult { .. }
        | IpcPayload::ZoomLevelAck { .. } => envelope.from == ProcessRole::Renderer,
    };

    if allowed {
        Ok(())
    } else {
        Err(codec_error(format!(
            "IPC payload is not allowed from process role {}",
            envelope.from
        )))
    }
}

/// Reject malformed scalar values before they reach the renderer or UI.
fn validate_payload(envelope: &IpcEnvelope) -> Result<(), BrowserError> {
    let invalid = match &envelope.payload {
        IpcPayload::Navigate {
            url,
            view_width_dip,
            view_height_dip,
            device_scale,
            ..
        } => {
            url.trim().is_empty()
                || url.len() > MAX_IPC_URL_BYTES
                || *view_width_dip > MAX_VIEWPORT_DIMENSION
                || *view_height_dip > MAX_VIEWPORT_DIMENSION
                || !device_scale.is_finite()
                || *device_scale < 0.0
                || *device_scale > 8.0
        }
        IpcPayload::PaintTick {
            view_width_dip,
            view_height_dip,
            device_scale,
            ..
        } => {
            *view_width_dip > MAX_VIEWPORT_DIMENSION
                || *view_height_dip > MAX_VIEWPORT_DIMENSION
                || !device_scale.is_finite()
                || *device_scale < 0.0
                || *device_scale > 8.0
        }
        IpcPayload::SetZoomLevel { zoom_factor, .. }
        | IpcPayload::ZoomLevelAck { zoom_factor, .. } => {
            !zoom_factor.is_finite() || !(0.25..=5.0).contains(zoom_factor)
        }
        IpcPayload::OsrInput {
            x_permille,
            y_permille,
            kind,
            key,
            ..
        } => {
            *x_permille > 1000
                || *y_permille > 1000
                || kind.trim().is_empty()
                || kind.len() > 64
                || key.as_ref().is_some_and(|value| value.len() > 256)
        }
        IpcPayload::NavigationCommitted {
            url,
            title,
            frame_width,
            frame_height,
            ..
        } => {
            url.trim().is_empty()
                || url.len() > MAX_IPC_URL_BYTES
                || title.len() > 16 * 1024
                || *frame_width > MAX_VIEWPORT_DIMENSION
                || *frame_height > MAX_VIEWPORT_DIMENSION
        }
        IpcPayload::FindInPage { query, .. } | IpcPayload::FindInPageResult { query, .. } => {
            query.len() > 16 * 1024
        }
        _ => false,
    };

    if invalid {
        Err(codec_error("IPC payload failed validation".to_owned()))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_ping_json() {
        let msg = IpcEnvelope::ping(ProcessRole::Network, 7);
        let bytes = encode_json(&msg).unwrap();
        let back = decode_json(&bytes).unwrap();
        assert_eq!(back, msg);
    }

    #[test]
    fn decode_rejects_bad_version_after_parse() {
        let mut msg = IpcEnvelope::ping(ProcessRole::Browser, 1);
        msg.version = 0;
        let bytes = serde_json::to_vec(&msg).unwrap();
        assert!(matches!(
            decode_json(&bytes),
            Err(BrowserError::UnsupportedProtocol { .. })
        ));
    }

    #[test]
    fn decode_v1_navigation_committed_backward_compatible_json() {
        let json = r#"{
            "version": 1,
            "from": "renderer",
            "payload": {
                "type": "navigation_committed",
                "tab_id": 1,
                "url": "https://example.test/",
                "title": "Example",
                "renderer_id": 1,
                "paint_backend": "mock",
                "frame_width": 4,
                "frame_height": 4,
                "osr_pixel_format": "bgra8",
                "osr_byte_len": 64,
                "osr_checksum_hex": "ab",
                "osr_preview_width": 2,
                "osr_preview_height": 2,
                "osr_preview_bgra_base64": "AA=="
            }
        }"#;
        let back = decode_json(json.as_bytes()).unwrap();
        assert_eq!(back.version, IpcEnvelope::PROTOCOL_VERSION);
        assert!(matches!(
            back.payload,
            IpcPayload::NavigationCommitted { tab_id: 1, .. }
        ));
    }

    #[test]
    fn migrate_toward_latest_is_noop_on_current() {
        let mut msg = IpcEnvelope::ping(ProcessRole::Renderer, 3);
        assert!(!msg.migrate_toward_latest());
        assert_eq!(msg.version, IpcEnvelope::PROTOCOL_VERSION);
    }

    #[test]
    fn decode_rejects_oversized_frame_before_json_parse() {
        let bytes = vec![b' '; MAX_IPC_JSON_BYTES + 1];
        assert!(matches!(
            decode_json(&bytes),
            Err(BrowserError::Codec { .. })
        ));
    }

    #[test]
    fn rejects_browser_only_command_from_renderer() {
        let message = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Renderer,
            payload: IpcPayload::Navigate {
                tab_id: 1,
                url: "https://example.test/".into(),
                view_width_dip: 1280,
                view_height_dip: 720,
                device_scale: 1.0,
            },
        };
        assert!(matches!(
            encode_json(&message),
            Err(BrowserError::Codec { .. })
        ));
    }

    #[test]
    fn rejects_blank_navigation_url() {
        let message = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::Navigate {
                tab_id: 1,
                url: "  ".into(),
                view_width_dip: 1280,
                view_height_dip: 720,
                device_scale: 1.0,
            },
        };
        assert!(matches!(
            encode_json(&message),
            Err(BrowserError::Codec { .. })
        ));
    }
}
