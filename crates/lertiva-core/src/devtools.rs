//! E11 — CEF/Chromium remote debugging (opt-in, localhost-first).

use serde::Serialize;
use std::process::Command;

pub const DEFAULT_DEVTOOLS_PORT: u16 = 9222;
const ENV_ENABLE: &str = "LERTIVAINT_DEVTOOLS";
const ENV_PORT: &str = "LERTIVAINT_DEVTOOLS_PORT";
const ENV_BIND: &str = "LERTIVAINT_DEVTOOLS_BIND";
const ENV_POLICY_REMOTE: &str = "LERTIVAINT_DEVTOOLS_POLICY_REMOTE";
const ENV_UI_ACK: &str = "LERTIVAINT_DEVTOOLS_UI_ACK";
const ENV_STRICT: &str = "LERTIVAINT_DEVTOOLS_STRICT";

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DevToolsProductionGate {
    pub enabled: bool,
    pub port: u16,
    pub bind_host: String,
    pub localhost_only: bool,
    pub remote_policy: bool,
    pub ui_acknowledged: bool,
    pub strict_enabled: bool,
    pub production_ready: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DevToolsStatus {
    pub enabled: bool,
    pub port: u16,
    pub bind_host: String,
    pub inspector_url: Option<String>,
}

pub fn devtools_enabled() -> bool {
    std::env::var(ENV_ENABLE)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn remote_policy_allowed() -> bool {
    std::env::var(ENV_POLICY_REMOTE)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn devtools_port() -> u16 {
    std::env::var(ENV_PORT)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_DEVTOOLS_PORT)
}

pub fn devtools_bind_host() -> String {
    std::env::var(ENV_BIND).unwrap_or_else(|_| "127.0.0.1".into())
}

pub fn is_loopback_host(host: &str) -> bool {
    matches!(host, "127.0.0.1" | "localhost" | "::1" | "[::1]")
}

pub fn bind_allowed(host: &str) -> bool {
    is_loopback_host(host) || remote_policy_allowed()
}

pub fn strict_enabled() -> bool {
    std::env::var(ENV_STRICT)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn ui_acknowledged() -> bool {
    std::env::var(ENV_UI_ACK)
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn evaluate_devtools_production_gate() -> DevToolsProductionGate {
    let enabled = devtools_enabled();
    let port = devtools_port();
    let bind_host = devtools_bind_host();
    let localhost_only = is_loopback_host(&bind_host);
    let remote_policy = remote_policy_allowed();
    let bind_ok = bind_allowed(&bind_host);
    let ui_acknowledged = ui_acknowledged();
    let strict_enabled = strict_enabled();
    let production_ready = strict_enabled
        && enabled
        && bind_ok
        && ui_acknowledged
        && (!localhost_only || !remote_policy || bind_ok);
    DevToolsProductionGate {
        enabled,
        port,
        bind_host: bind_host.clone(),
        localhost_only,
        remote_policy,
        ui_acknowledged,
        strict_enabled,
        production_ready,
    }
}

pub fn devtools_status() -> DevToolsStatus {
    let enabled = devtools_enabled();
    let port = devtools_port();
    let bind_host = devtools_bind_host();
    let inspector_url = if enabled && bind_allowed(&bind_host) {
        Some(format!("http://{bind_host}:{port}"))
    } else {
        None
    };
    DevToolsStatus {
        enabled,
        port,
        bind_host,
        inspector_url,
    }
}

/// Chromium/CEF child env when DevTools is opt-in.
pub fn apply_remote_debugging_env(cmd: &mut Command) {
    if !devtools_enabled() {
        return;
    }
    let bind_host = devtools_bind_host();
    if !bind_allowed(&bind_host) {
        return;
    }
    let port = devtools_port();
    cmd.env(ENV_ENABLE, "1");
    cmd.env(ENV_PORT, port.to_string());
    cmd.env(ENV_BIND, &bind_host);
    cmd.env("REMOTE_DEBUGGING_PORT", port.to_string());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::ENV_LOCK;

    fn clear_devtools_env() {
        for key in [
            ENV_ENABLE,
            ENV_PORT,
            ENV_BIND,
            ENV_POLICY_REMOTE,
            ENV_UI_ACK,
            ENV_STRICT,
        ] {
            std::env::remove_var(key);
        }
    }

    #[test]
    fn blocks_non_localhost_without_policy() {
        assert!(!bind_allowed("0.0.0.0"));
        assert!(bind_allowed("127.0.0.1"));
    }

    #[test]
    fn gate_ready_localhost_opt_in() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_devtools_env();
        std::env::set_var(ENV_ENABLE, "1");
        std::env::set_var(ENV_UI_ACK, "1");
        std::env::set_var(ENV_STRICT, "1");
        let gate = evaluate_devtools_production_gate();
        assert!(gate.production_ready);
        clear_devtools_env();
    }

    #[test]
    fn remote_bind_requires_policy() {
        let _g = ENV_LOCK.lock().expect("env lock");
        clear_devtools_env();
        std::env::set_var(ENV_ENABLE, "1");
        std::env::set_var(ENV_BIND, "10.0.0.5");
        std::env::set_var(ENV_UI_ACK, "1");
        std::env::set_var(ENV_STRICT, "1");
        let gate = evaluate_devtools_production_gate();
        assert!(!gate.production_ready);
        std::env::set_var(ENV_POLICY_REMOTE, "1");
        let gate = evaluate_devtools_production_gate();
        assert!(gate.production_ready);
        clear_devtools_env();
    }
}
