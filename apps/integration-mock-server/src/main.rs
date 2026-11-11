//! Dev HTTP server matching `docs/PRODUCTION_SERVICES.md`.

use lertiva_integration_http::{serve, ServerConfig};
use std::env;

fn main() {
    let config = ServerConfig {
        bind: env::var("LERTIVAINT_MOCK_SERVER_BIND").unwrap_or_else(|_| "127.0.0.1".into()),
        port: env::var("LERTIVAINT_MOCK_SERVER_PORT").unwrap_or_else(|_| "9765".into()),
        log_prefix: "mock-server",
    };
    serve(&config);
}
