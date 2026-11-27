//! Option D — dev-only forward to a localhost HTTP bridge (Cursor Desktop MCP sidecar).
//! Cloud agents cannot reach this; operators run a local listener while developing.

use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::Path;

pub const SHELL_CURSOR_MCP_LOCAL_CONTRACT: &str = "shell-cursor-mcp-local-v1";
const DEFAULT_MCP_LOCAL: &str = "http://127.0.0.1:9780/lertivaint/explorer-operator";

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellCursorMcpLocalPreflight {
    pub contract: String,
    pub mcp_local_url_configured: bool,
    pub mcp_local_url: Option<String>,
    pub dev_only: bool,
    pub setup_hint: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellCursorMcpLocalResult {
    pub contract: String,
    pub launch_method: String,
    pub bundle_path: String,
    pub response_preview: String,
    pub http_status: u16,
}

#[derive(Deserialize)]
struct McpLocalAck {
    message: Option<String>,
    tools: Option<Vec<String>>,
}

pub fn resolve_mcp_local_url() -> Option<String> {
    if let Ok(url) = std::env::var("LERTIVAINT_CURSOR_MCP_LOCAL_URL") {
        let trimmed = url.trim();
        if trimmed.starts_with("http://127.0.0.1")
            || trimmed.starts_with("http://localhost")
            || trimmed.starts_with("http://[::1]")
        {
            return Some(trimmed.to_string());
        }
    }
    if std::env::var("LERTIVAINT_CURSOR_MCP_LOCAL_ENABLE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
    {
        return Some(DEFAULT_MCP_LOCAL.to_string());
    }
    None
}

pub fn mcp_local_preflight() -> ShellCursorMcpLocalPreflight {
    let url = resolve_mcp_local_url();
    let mcp_local_url_configured = url.is_some();
    let setup_hint = if mcp_local_url_configured {
        "Localhost MCP bridge enabled — dev machine only".into()
    } else {
        "Dev only: launchctl setenv LERTIVAINT_CURSOR_MCP_LOCAL_URL http://127.0.0.1:9780/... or LERTIVAINT_CURSOR_MCP_LOCAL_ENABLE=1".into()
    };
    ShellCursorMcpLocalPreflight {
        contract: SHELL_CURSOR_MCP_LOCAL_CONTRACT.to_string(),
        mcp_local_url_configured,
        mcp_local_url: url,
        dev_only: true,
        setup_hint,
    }
}

pub fn forward_bundle_mcp_local(
    bundle_json: &str,
    bundle_path: &Path,
    user_goal: Option<&str>,
    suggested_tools: &[&str],
) -> Result<ShellCursorMcpLocalResult, String> {
    let url =
        resolve_mcp_local_url().ok_or("Localhost MCP URL not configured (option D, dev-only).")?;
    let excerpt = if bundle_json.len() > 32_000 {
        format!("{}…", &bundle_json[..32_000])
    } else {
        bundle_json.to_string()
    };
    let body = json!({
        "contract": SHELL_CURSOR_MCP_LOCAL_CONTRACT,
        "goal": user_goal,
        "bundle_path": bundle_path.to_string_lossy(),
        "bundle_excerpt": excerpt,
        "suggested_tools": suggested_tools,
    });
    let response = ureq::post(&url)
        .set("Content-Type", "application/json")
        .send_string(&body.to_string())
        .map_err(|e| format!("Localhost MCP bridge unreachable: {e}"))?;
    let http_status = response.status();
    let text = response.into_string().unwrap_or_default();
    if http_status < 200 || http_status >= 300 {
        return Err(format!(
            "Localhost MCP HTTP {http_status}: {}",
            text.chars().take(300).collect::<String>()
        ));
    }
    let preview = serde_json::from_str::<McpLocalAck>(&text)
        .map(|ack| {
            ack.message.unwrap_or_else(|| {
                ack.tools
                    .map(|t| t.join(", "))
                    .unwrap_or_else(|| "ok".into())
            })
        })
        .unwrap_or_else(|_| text.chars().take(200).collect());
    Ok(ShellCursorMcpLocalResult {
        contract: SHELL_CURSOR_MCP_LOCAL_CONTRACT.to_string(),
        launch_method: "mcp_local_http_v1".into(),
        bundle_path: bundle_path.to_string_lossy().into_owned(),
        response_preview: preview,
        http_status,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_loopback_url() {
        std::env::set_var(
            "LERTIVAINT_CURSOR_MCP_LOCAL_URL",
            "https://evil.example/mcp",
        );
        assert!(resolve_mcp_local_url().is_none());
        std::env::remove_var("LERTIVAINT_CURSOR_MCP_LOCAL_URL");
    }
}
