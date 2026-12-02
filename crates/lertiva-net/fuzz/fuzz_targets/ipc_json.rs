#![no_main]

use libfuzzer_sys::fuzz_target;
use lertiva_core::ipc_codec::{decode_json, encode_json};

fuzz_target!(|data: &[u8]| {
    // Decode arbitrary bytes, including malformed UTF-8/JSON, to exercise the
    // boundary parser. Any accepted envelope must survive a codec round-trip.
    if let Ok(envelope) = decode_json(data) {
        let encoded = encode_json(&envelope).expect("decoded envelope must encode");
        let decoded = decode_json(&encoded).expect("encoded envelope must decode");
        assert_eq!(decoded, envelope);
    }
});
