//! Newline-delimited JSON frames (ADR-002).

use lertiva_core::ipc_codec::{decode_json, encode_json};
use lertiva_core::{BrowserError, IpcEnvelope};
use std::io::{BufRead, Write};

pub fn write_frame<W: Write>(writer: &mut W, envelope: &IpcEnvelope) -> Result<(), BrowserError> {
    let bytes = encode_json(envelope)?;
    writer.write_all(&bytes).map_err(|e| BrowserError::Codec {
        message: e.to_string(),
    })?;
    writer.write_all(b"\n").map_err(|e| BrowserError::Codec {
        message: e.to_string(),
    })?;
    writer.flush().map_err(|e| BrowserError::Codec {
        message: e.to_string(),
    })
}

pub fn read_frame<R: BufRead>(reader: &mut R) -> Result<Option<IpcEnvelope>, BrowserError> {
    let mut line = String::new();
    let n = reader
        .read_line(&mut line)
        .map_err(|e| BrowserError::Codec {
            message: e.to_string(),
        })?;
    if n == 0 {
        return Ok(None);
    }
    if line.trim().is_empty() {
        return Ok(None);
    }
    decode_json(line.as_bytes()).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lertiva_core::{IpcEnvelope, ProcessRole};

    #[test]
    fn frame_roundtrip() {
        let msg = IpcEnvelope::ping(ProcessRole::Browser, 9);
        let mut buf = Vec::new();
        write_frame(&mut buf, &msg).unwrap();
        let mut cursor = std::io::Cursor::new(buf);
        let back = read_frame(&mut cursor).unwrap().unwrap();
        assert_eq!(back, msg);
    }
}
