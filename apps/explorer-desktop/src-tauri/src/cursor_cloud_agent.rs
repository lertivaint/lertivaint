//! Cursor Cloud Agent launch (API + optional local `agent` CLI preflight).
//! Secrets: `CURSOR_API_KEY` only (never commit). GUI apps may need `launchctl setenv`.

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const SHELL_CURSOR_AGENT_LAUNCH_CONTRACT: &str = "shell-cursor-agent-launch-v1";
const CURSOR_AGENTS_API: &str = "https://api.cursor.com/v1/agents";
const DEFAULT_REPO_URL: &str = "https://github.com/lertivaint/lertivaint";
const DEFAULT_STARTING_REF: &str = "main";

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellCursorAgentPreflight {
    pub contract: String,
    pub api_key_configured: bool,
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
    let agent_cli_path = resolve_agent_cli().map(|p| p.to_string_lossy().into_owned());
    let machine_target = std::env::var("LERTIVAINT_CURSOR_AGENT_MACHINE")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let setup_hint = if api_key_configured {
        "CURSOR_API_KEY set — Explorer can POST /v1/agents".into()
    } else {
        "Set CURSOR_API_KEY (Dashboard → API Keys). GUI app: launchctl setenv CURSOR_API_KEY … then restart Explorer, or LERTIVAINT_CURSOR_API_KEY_FILE=/path".into()
    };
    ShellCursorAgentPreflight {
        contract: SHELL_CURSOR_AGENT_LAUNCH_CONTRACT.to_string(),
        api_key_configured,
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
        format!("{}…\n(truncated; full file on operator Mac)", &bundle_json[..24_000])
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

pub fn launch_cursor_cloud_agent(
    bundle_json: &str,
    bundle_path: &Path,
    user_goal: Option<&str>,
) -> Result<ShellCursorAgentLaunchResult, String> {
    let api_key = resolve_api_key().ok_or(
        "CURSOR_API_KEY missing (or LERTIVAINT_CURSOR_API_KEY_FILE). See MAC_EXPLORER_OPERATIONS.md",
    )?;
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

    let auth = basic_auth_header(&api_key);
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn prompt_includes_bundle_path() {
        let prompt = build_cursor_agent_prompt(r#"{"contract":"x"}"#, Path::new("/tmp/b.json"), None);
        assert!(prompt.contains("/tmp/b.json"));
        assert!(prompt.contains("parity gaps"));
    }

    #[test]
    fn basic_auth_is_non_empty() {
        let header = basic_auth_header("test-key");
        assert!(header.starts_with("Basic "));
    }
}