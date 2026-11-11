//! File-backed Zip / Arc / Page HTTP API for staging and production deploys.

use lertiva_bridge::integration_data_root;
use lertiva_integration_http::{serve, ServerConfig};
use std::env;
use std::path::Path;

fn ensure_data_root() {
    let root = integration_data_root();
    if !Path::new(&root).is_dir() {
        eprintln!(
            "integration-production-server: LERTIVAINT_DATA_ROOT must be an existing directory ({})",
            root.display()
        );
        std::process::exit(1);
    }
}

fn ensure_bearer_token() {
    let ok = env::var("LERTIVAINT_INTEGRATION_SERVER_TOKEN").is_ok_and(|t| !t.is_empty())
        || env::var("LERTIVAINT_MOCK_SERVER_TOKEN").is_ok_and(|t| !t.is_empty());
    if !ok {
        eprintln!(
            "integration-production-server: set LERTIVAINT_INTEGRATION_SERVER_TOKEN (or LERTIVAINT_MOCK_SERVER_TOKEN)"
        );
        std::process::exit(1);
    }
}

fn main() {
    ensure_data_root();
    ensure_bearer_token();
    let config = ServerConfig {
        bind: env::var("LERTIVAINT_PRODUCTION_SERVER_BIND").unwrap_or_else(|_| "0.0.0.0".into()),
        port: env::var("LERTIVAINT_PRODUCTION_SERVER_PORT")
            .or_else(|_| env::var("LERTIVAINT_MOCK_SERVER_PORT"))
            .unwrap_or_else(|_| "9765".into()),
        log_prefix: "integration-production",
    };
    serve(&config);
}
