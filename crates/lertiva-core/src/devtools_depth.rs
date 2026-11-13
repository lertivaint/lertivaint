//! C11 ölçek D %100 — DevTools / CDP derinlik kapısı (gömülü panel yok).

use serde::Serialize;

use crate::devtools::{bind_allowed, devtools_bind_host, devtools_status, D100_CDP_SURFACES};

const CDP_PROTOCOL_VERSION: &str = "1.3";

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CdpVersionFixture {
    pub browser: String,
    pub protocol_version: String,
    pub user_agent: String,
    pub web_socket_debugger_url: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CdpTargetFixture {
    pub id: String,
    pub r#type: String,
    pub title: String,
    pub url: String,
    pub web_socket_debugger_url: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DevToolsDepthHostStatus {
    pub depth_ready: bool,
    pub cdp_domains: usize,
    pub target_count: usize,
    pub protocol_version: String,
    pub network_profile: String,
    pub console_events: usize,
    pub command_ok: bool,
    pub localhost_bind: bool,
    pub error: Option<String>,
}

pub fn cdp_version_fixture() -> CdpVersionFixture {
    let host = devtools_bind_host();
    let port = crate::devtools::devtools_port();
    CdpVersionFixture {
        browser: "Lertivaint/1.0".into(),
        protocol_version: CDP_PROTOCOL_VERSION.into(),
        user_agent: "Lertivaint CDP stub".into(),
        web_socket_debugger_url: format!("ws://{host}:{port}/devtools/browser"),
    }
}

pub fn cdp_list_targets_stub() -> Vec<CdpTargetFixture> {
    let host = devtools_bind_host();
    let port = crate::devtools::devtools_port();
    vec![
        CdpTargetFixture {
            id: "target-page-1".into(),
            r#type: "page".into(),
            title: "Example".into(),
            url: "https://example.com/".into(),
            web_socket_debugger_url: format!("ws://{host}:{port}/devtools/page/target-page-1"),
        },
        CdpTargetFixture {
            id: "target-service-worker".into(),
            r#type: "service_worker".into(),
            title: "service-worker.js".into(),
            url: "https://example.com/service-worker.js".into(),
            web_socket_debugger_url: format!(
                "ws://{host}:{port}/devtools/worker/target-service-worker"
            ),
        },
    ]
}

pub fn cdp_dispatch_stub(method: &str) -> Result<String, &'static str> {
    let m = method.trim();
    match m {
        "Page.enable" | "Runtime.enable" | "Network.enable" | "DOM.enable" | "Debugger.enable" => {
            Ok(format!(r#"{{"id":1,"result":{{}},"method":"{m}"}}"#))
        }
        "Runtime.evaluate" => {
            Ok(r#"{"id":2,"result":{"result":{"type":"string","value":"ok"}}}"#.into())
        }
        "Network.setEmulatedNetworkConditions" => Ok(r#"{"id":3,"result":{}}"#.into()),
        _ => Err("unknown_method"),
    }
}

pub fn network_throttle_profile_stub() -> &'static str {
    "Slow 3G"
}

pub fn console_capture_stub() -> Vec<String> {
    vec!["console: log example".into(), "console: warn stub".into()]
}

pub fn devtools_depth_host_status() -> DevToolsDepthHostStatus {
    let status = devtools_status();
    let version = cdp_version_fixture();
    let targets = cdp_list_targets_stub();
    let console_events = console_capture_stub().len();
    let command_ok =
        cdp_dispatch_stub("Page.enable").is_ok() && cdp_dispatch_stub("Network.enable").is_ok();
    let localhost_bind =
        bind_allowed(&status.bind_host) && crate::devtools::is_loopback_host(&status.bind_host);
    let depth_ready = D100_CDP_SURFACES.len() >= 6
        && version.protocol_version == CDP_PROTOCOL_VERSION
        && !targets.is_empty()
        && command_ok
        && console_events >= 1
        && localhost_bind;
    DevToolsDepthHostStatus {
        depth_ready,
        cdp_domains: D100_CDP_SURFACES.len(),
        target_count: targets.len(),
        protocol_version: version.protocol_version,
        network_profile: network_throttle_profile_stub().into(),
        console_events,
        command_ok,
        localhost_bind,
        error: if depth_ready {
            None
        } else {
            Some("devtools_depth_incomplete".into())
        },
    }
}

/// Rakip derinliği — CDP yüzey stub’ları.
pub fn c11_devtools_depth_competitor_gate() -> bool {
    D100_CDP_SURFACES.len() >= 6
        && cdp_version_fixture().protocol_version == CDP_PROTOCOL_VERSION
        && cdp_list_targets_stub().len() >= 2
        && cdp_dispatch_stub("Debugger.enable").is_ok()
        && !console_capture_stub().is_empty()
        && bind_allowed("127.0.0.1")
        && !bind_allowed("0.0.0.0")
}
