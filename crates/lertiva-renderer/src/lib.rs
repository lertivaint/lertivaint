//! Renderer process message handling (Faz 2.5 — mock paint until CEF).

use lertiva_core::ipc_codec::{decode_json, encode_json};
use lertiva_core::process_model::SiteKey;
use lertiva_core::{BrowserError, IpcEnvelope, IpcPayload, ProcessRole};
use std::io::{BufRead, BufReader, Write};

/// Handle one inbound envelope; returns outbound replies (0..n).
pub fn handle_envelope(envelope: &IpcEnvelope) -> Result<Vec<IpcEnvelope>, BrowserError> {
    envelope.validate_version()?;
    let mut out = Vec::new();
    match &envelope.payload {
        IpcPayload::Ping { nonce } => out.push(IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Renderer,
            payload: IpcPayload::Pong { nonce: *nonce },
        }),
        IpcPayload::Navigate { tab_id, url } => {
            let parsed = lertiva_net::parse_url(url).map_err(|e| BrowserError::Codec {
                message: e.to_string(),
            })?;
            let site = SiteKey::from_host(&parsed.host);
            let renderer_id = site.0.len() as u32 % 10_000 + 1;
            out.push(IpcEnvelope {
                version: IpcEnvelope::PROTOCOL_VERSION,
                from: ProcessRole::Renderer,
                payload: IpcPayload::NavigationCommitted {
                    tab_id: *tab_id,
                    url: url.clone(),
                    title: parsed.host.clone(),
                    renderer_id,
                },
            });
        }
        IpcPayload::Shutdown => {}
        _ => {}
    }
    Ok(out)
}

/// Newline-delimited JSON IPC loop on stdin/stdout (blocking).
pub fn run_stdio_loop<R, W>(reader: R, mut writer: W) -> Result<(), BrowserError>
where
    R: BufRead,
    W: Write,
{
    for line in reader.lines() {
        let line = line.map_err(|e| BrowserError::Codec {
            message: e.to_string(),
        })?;
        if line.trim().is_empty() {
            continue;
        }
        let inbound = decode_json(line.as_bytes())?;
        if matches!(inbound.payload, IpcPayload::Shutdown) {
            break;
        }
        for reply in handle_envelope(&inbound)? {
            let bytes = encode_json(&reply)?;
            writer.write_all(&bytes).map_err(|e| BrowserError::Codec {
                message: e.to_string(),
            })?;
            writer.write_all(b"\n").map_err(|e| BrowserError::Codec {
                message: e.to_string(),
            })?;
            writer.flush().ok();
        }
    }
    Ok(())
}

/// Entry used by the `explorer-renderer` binary.
pub fn run_main() -> Result<(), BrowserError> {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    run_stdio_loop(BufReader::new(stdin.lock()), stdout.lock())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lertiva_core::IpcEnvelope;

    #[test]
    fn navigate_returns_committed() {
        let msg = IpcEnvelope {
            version: IpcEnvelope::PROTOCOL_VERSION,
            from: ProcessRole::Browser,
            payload: IpcPayload::Navigate {
                tab_id: 1,
                url: "https://example.com/".into(),
            },
        };
        let replies = handle_envelope(&msg).unwrap();
        assert_eq!(replies.len(), 1);
        assert!(matches!(
            replies[0].payload,
            IpcPayload::NavigationCommitted { tab_id: 1, .. }
        ));
    }
}
