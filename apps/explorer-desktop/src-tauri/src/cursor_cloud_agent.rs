//! Cursor Cloud Agent launch (relay option A or direct API option E).
//! Secrets: `CURSOR_API_KEY` only on direct path (never commit). GUI apps may need `launchctl setenv`.

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const SHELL_CURSOR_AGENT_LAUNCH_CONTRACT: &str = "shell-cursor-agent-launch-v1";
pub const SHELL_CURSOR_AGENT_RELAY_CONTRACT: &str = "shell-cursor-agent-relay-v1";
const CURSOR_AGENTS_API: &str = "https://api.cursor.com/v1/agents";
const DEFAULT_REPO_URL: &str = "https://github.com/lertivaint/lertivaint";
const DEFAULT_STARTING_REF: &str = "main";

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellCursorAgentPreflight {
    pub contract: String,
    pub api_key_configured: bool,
    pub relay_url_configured: bool,
    pub relay_url_host: Option<String>,
    pub preferred_launch_method: String,
    pub agent_cli_found: bool,
    pub agent_cli_path: Option<String>,
    pub default_repo_url: String,
    pub default_starting_ref: String,
    pub machine_target: Option<String>,
    pub setup_hint: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellCursorAgentLaunchResult {
    pub contract: String,
    pub launch_method: String,
    pub agent_id: Option<String>,
    pub agent_url: Option<String>,
    pub bundle_path: String,
    pub prompt_chars: usize,
}

#[derive(Deserialize)]
struct CreateAgentResponse {
    agent: CreatedAgent,
}

#[derive(Deserialize)]
struct CreatedAgent {
    id: String,
    url: Option<String>,
}

#[derive(Deserialize)]
struct RelayLaunchResponse {
    agent_id: Option<String>,
    agent_url: Option<String>,
    error: Option<String>,
}

fn resolve_relay_url() -> Option<String> {
    std::env::var("LERTIVAINT_CURSOR_AGENT_RELAY_URL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && (s.starts_with("https://") || s.starts_with("http://")))
}

fn relay_bearer_token() -> Option<String> {
    std::env::var("LERTIVAINT_CURSOR_RELAY_TOKEN")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn relay_url_host_for_status(url: &str) -> Option<String> {
    let after_scheme = url.split("://").nth(1)?;
    let host = after_scheme.split('/').next()?;
    Some(host.to_string())
}

fn resolve_api_key() -> Option<String> {
    if let Ok(key) = std::env::var("CURSOR_API_KEY") {
        let trimmed = key.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    let path = std::env::var("LERTIVAINT_CURSOR_API_KEY_FILE").ok();
    let path = path.as_deref().map(Path::new);
    let Some(path) = path.filter(|p| p.is_file()) else {
        return None;
    };
    std::fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn resolve_agent_cli() -> Option<PathBuf> {
    if let Ok(bin) = std::env::var("LERTIVAINT_CURSOR_AGENT_BIN") {
        let path = PathBuf::from(bin.trim());
        if path.is_file() {
            return Some(path);
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        let path = PathBuf::from(home).join(".local/bin/agent");
        if path.is_file() {
            return Some(path);
        }
    }
    for candidate in ["agent", "/usr/local/bin/agent"] {
        let path = PathBuf::from(candidate);
        if path.is_file() {
            return Some(path);
        }
        if candidate == "agent" {
            if let Ok(which) = Command::new("which").arg("agent").output() {
                if which.status.success() {
                    let text = String::from_utf8_lossy(&which.stdout).trim().to_string();
                    if !text.is_empty() {
                        return Some(PathBuf::from(text));
                    }
                }
            }
        }
    }
    None
}

pub fn cursor_agent_preflight() -> ShellCursorAgentPreflight {
    let api_key_configured = resolve_api_key().is_some();
    let relay_url = resolve_relay_url();
    let relay_url_configured = relay_url.is_some();
    let relay_url_host = relay_url.as_deref().and_then(relay_url_host_for_status);
    let preferred_launch_method = if relay_url_configured {
        "relay".into()
    } else if api_key_configured {
        "direct_api".into()
    } else {
        "none".into()
    };
    let agent_cli_path = resolve_agent_cli().map(|p| p.to_string_lossy().into_owned());
    let machine_target = std::env::var("LERTIVAINT_CURSOR_AGENT_MACHINE")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let setup_hint = if relay_url_configured {
        "Relay URL set — Explorer POSTs bundle to your endpoint (no CURSOR_API_KEY on ship)".into()
    } else if api_key_configured {
        "CURSOR_API_KEY set — Explorer can POST /v1/agents".into()
    } else {
        "Set LERTIVAINT_CURSOR_AGENT_RELAY_URL (option A) or CURSOR_API_KEY (option E). GUI: launchctl setenv … then restart Explorer".into()
    };
    ShellCursorAgentPreflight {
        contract: SHELL_CURSOR_AGENT_LAUNCH_CONTRACT.to_string(),
        api_key_configured,
        relay_url_configured,
        relay_url_host,
        preferred_launch_method,
        agent_cli_found: agent_cli_path.is_some(),
        agent_cli_path,
        default_repo_url: std::env::var("LERTIVAINT_CURSOR_AGENT_REPO_URL")
            .unwrap_or_else(|_| DEFAULT_REPO_URL.to_string()),
        default_starting_ref: std::env::var("LERTIVAINT_CURSOR_AGENT_REF")
            .unwrap_or_else(|_| DEFAULT_STARTING_REF.to_string()),
        machine_target,
        setup_hint,
    }
}

fn repo_url() -> String {
    std::env::var("LERTIVAINT_CURSOR_AGENT_REPO_URL")
        .unwrap_or_else(|_| DEFAULT_REPO_URL.to_string())
}

fn starting_ref() -> String {
    std::env::var("LERTIVAINT_CURSOR_AGENT_REF")
        .unwrap_or_else(|_| DEFAULT_STARTING_REF.to_string())
}

pub fn build_cursor_agent_prompt(
    bundle_json: &str,
    bundle_path: &Path,
    user_goal: Option<&str>,
) -> String {
    let goal = user_goal
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Continue the Lertivaint Explorer Mac operator backlog from the attached bundle (parity gaps first).");
    let bundle_excerpt = if bundle_json.len() > 24_000 {
        format!(
            "{}…\n(truncated; full file on operator Mac)",
            &bundle_json[..24_000]
        )
    } else {
        bundle_json.to_string()
    };
    format!(
        "{goal}\n\n\
Operator context (JSON bundle — also on Mac at `{path}`):\n\n\
```json\n{excerpt}\n```\n\n\
Follow AGENTS.md and repo conventions. Branch: cursor/<descriptive-name>-7ba5. \
Open a PR when done; do not paste secrets from the bundle.",
        goal = goal.trim(),
        path = bundle_path.display(),
        excerpt = bundle_excerpt.trim(),
    )
}

fn basic_auth_header(api_key: &str) -> String {
    let token = base64::engine::general_purpose::STANDARD.encode(format!("{api_key}:"));
    format!("Basic {token}")
}

fn launch_cursor_cloud_agent_via_relay(
    bundle_json: &str,
    bundle_path: &Path,
    user_goal: Option<&str>,
    relay_url: &str,
) -> Result<ShellCursorAgentLaunchResult, String> {
    let prompt_text = build_cursor_agent_prompt(bundle_json, bundle_path, user_goal);
    let prompt_chars = prompt_text.chars().count();
    let body = json!({
        "contract": SHELL_CURSOR_AGENT_RELAY_CONTRACT,
        "bundle_json": bundle_json,
        "bundle_path": bundle_path.to_string_lossy(),
        "goal": user_goal,
        "prompt_text": prompt_text,
        "repo_url": repo_url(),
        "starting_ref": starting_ref(),
    });
    let mut request = ureq::post(relay_url).set("Content-Type", "application/json");
    if let Some(token) = relay_bearer_token() {
        request = request.set("Authorization", &format!("Bearer {token}"));
    }
    let response = request
        .send_string(&body.to_string())
        .map_err(|e| format!("Cursor relay request failed: {e}"))?;
    let status = response.status();
    let text = response
        .into_string()
        .map_err(|e| format!("Cursor relay response body: {e}"))?;
    if status != 200 && status != 201 {
        return Err(format!(
            "Cursor relay HTTP {status}: {}",
            text.chars().take(500).collect::<String>()
        ));
    }
    let parsed: RelayLaunchResponse =
        serde_json::from_str(&text).map_err(|e| format!("Cursor relay JSON: {e} — {text}"))?;
    if let Some(err) = parsed.error.filter(|e| !e.is_empty()) {
        return Err(err);
    }
    Ok(ShellCursorAgentLaunchResult {
        contract: SHELL_CURSOR_AGENT_LAUNCH_CONTRACT.to_string(),
        launch_method: "operator_relay_v1".into(),
        agent_id: parsed.agent_id,
        agent_url: parsed.agent_url,
        bundle_path: bundle_path.to_string_lossy().into_owned(),
        prompt_chars,
    })
}

fn launch_cursor_cloud_agent_direct(
    bundle_json: &str,
    bundle_path: &Path,
    user_goal: Option<&str>,
    api_key: &str,
) -> Result<ShellCursorAgentLaunchResult, String> {
    let prompt_text = build_cursor_agent_prompt(bundle_json, bundle_path, user_goal);
    let prompt_chars = prompt_text.chars().count();

    let auto_pr = std::env::var("LERTIVAINT_CURSOR_AGENT_AUTO_PR")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(true);

    let mut body = json!({
        "name": "Lertivaint Explorer operator",
        "prompt": { "text": prompt_text },
        "repos": [{
            "url": repo_url(),
            "startingRef": starting_ref(),
        }],
        "autoCreatePR": auto_pr,
    });

    if let Ok(machine) = std::env::var("LERTIVAINT_CURSOR_AGENT_MACHINE") {
        let name = machine.trim();
        if !name.is_empty() {
            body["env"] = json!({ "type": "machine", "name": name });
        }
    }

    let auth = basic_auth_header(api_key);
    let response = ureq::post(CURSOR_AGENTS_API)
        .set("Authorization", &auth)
        .set("Content-Type", "application/json")
        .send_string(&body.to_string())
        .map_err(|e| format!("Cursor API request failed: {e}"))?;

    let status = response.status();
    let text = response
        .into_string()
        .map_err(|e| format!("Cursor API response body: {e}"))?;

    if status != 200 && status != 201 {
        return Err(format!(
            "Cursor API HTTP {status}: {}",
            text.chars().take(500).collect::<String>()
        ));
    }

    let parsed: CreateAgentResponse =
        serde_json::from_str(&text).map_err(|e| format!("Cursor API JSON: {e} — {text}"))?;

    Ok(ShellCursorAgentLaunchResult {
        contract: SHELL_CURSOR_AGENT_LAUNCH_CONTRACT.to_string(),
        launch_method: "cloud_api_v1".into(),
        agent_id: Some(parsed.agent.id),
        agent_url: parsed.agent.url,
        bundle_path: bundle_path.to_string_lossy().into_owned(),
        prompt_chars,
    })
}

pub fn launch_cursor_cloud_agent(
    bundle_json: &str,
    bundle_path: &Path,
    user_goal: Option<&str>,
) -> Result<ShellCursorAgentLaunchResult, String> {
    if let Some(relay_url) = resolve_relay_url() {
        return launch_cursor_cloud_agent_via_relay(
            bundle_json,
            bundle_path,
            user_goal,
            &relay_url,
        );
    }
    let api_key = resolve_api_key().ok_or(
        "No relay URL and no CURSOR_API_KEY. Set LERTIVAINT_CURSOR_AGENT_RELAY_URL or CURSOR_API_KEY. See MAC_EXPLORER_OPERATIONS.md",
    )?;
    launch_cursor_cloud_agent_direct(bundle_json, bundle_path, user_goal, &api_key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn prompt_includes_bundle_path() {
        let prompt =
            build_cursor_agent_prompt(r#"{"contract":"x"}"#, Path::new("/tmp/b.json"), None);
        assert!(prompt.contains("/tmp/b.json"));
        assert!(prompt.contains("parity gaps"));
    }

    #[test]
    fn basic_auth_is_non_empty() {
        let header = basic_auth_header("test-key");
        assert!(header.starts_with("Basic "));
    }

    #[test]
    fn relay_host_parsing() {
        let host = relay_url_host_for_status("https://relay.example.com/v1/cursor-agent").unwrap();
        assert_eq!(host, "relay.example.com");
    }
}
