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
}
