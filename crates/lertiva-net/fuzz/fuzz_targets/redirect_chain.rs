#![no_main]

use libfuzzer_sys::fuzz_target;
use lertiva_net::{follow_redirects, RedirectResponse};

fuzz_target!(|data: &[u8]| {
    let Ok(start) = std::str::from_utf8(data) else {
        return;
    };
    let _ = follow_redirects(start, |url| {
        Ok(RedirectResponse {
            status: 302,
            location: format!("{}/fuzz", url),
        })
    });
});
