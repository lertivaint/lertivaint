//! JSON codec for IPC envelopes (ADR-002).

use crate::{BrowserError, IpcEnvelope};

pub fn encode_json(envelope: &IpcEnvelope) -> Result<Vec<u8>, BrowserError> {
    serde_json::to_vec(envelope).map_err(|e| BrowserError::Codec {
        message: e.to_string(),
    })
}

pub fn decode_json(bytes: &[u8]) -> Result<IpcEnvelope, BrowserError> {
    let envelope: IpcEnvelope = serde_json::from_slice(bytes).map_err(|e| BrowserError::Codec {
        message: e.to_string(),
    })?;
    envelope.validate_version()?;
    Ok(envelope)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ProcessRole;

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
            crate::IpcPayload::NavigationCommitted { tab_id: 1, .. }
        ));
    }

    #[test]
    fn migrate_toward_latest_is_noop_on_current() {
        let mut msg = IpcEnvelope::ping(ProcessRole::Renderer, 3);
        assert!(!msg.migrate_toward_latest());
        assert_eq!(msg.version, IpcEnvelope::PROTOCOL_VERSION);
    }
}
