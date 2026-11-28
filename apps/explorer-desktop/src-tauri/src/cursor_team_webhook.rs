//! Option C — post operator bundle summary to Slack or Linear (incoming webhook URL).

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;

pub const SHELL_CURSOR_AGENT_WEBHOOK_CONTRACT: &str = "shell-cursor-agent-webhook-v1";

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellCursorWebhookPreflight {
    pub contract: String,
    pub webhook_url_configured: bool,
    pub webhook_kind: String,
    pub setup_hint: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellCursorWebhookResult {
    pub contract: String,
    pub launch_method: String,
    pub webhook_kind: String,
    pub open_url: Option<String>,
    pub bundle_path: String,
    pub payload_chars: usize,
    pub http_status: u16,
}

#[derive(Deserialize)]
struct WebhookAck {
    url: Option<String>,
    open_url: Option<String>,
    thread_url: Option<String>,
    agent_url: Option<String>,
    #[allow(dead_code)]
    ok: Option<bool>,
}

fn resolve_webhook_url() -> Option<String> {
    std::env::var("LERTIVAINT_CURSOR_AGENT_WEBHOOK_URL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && (s.starts_with("https://") || s.starts_with("http://")))
}

fn webhook_bearer_token() -> Option<String> {
    std::env::var("LERTIVAINT_CURSOR_WEBHOOK_TOKEN")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn webhook_kind() -> String {
    let raw = std::env::var("LERTIVAINT_CURSOR_AGENT_WEBHOOK_KIND").unwrap_or_default();
    let kind = raw.trim().to_lowercase();
    if kind == "slack" || kind == "linear" {
        kind
    } else {
        "generic".into()
    }
}

pub fn webhook_preflight() -> ShellCursorWebhookPreflight {
    let webhook_url_configured = resolve_webhook_url().is_some();
    let kind = webhook_kind();
    let setup_hint = if webhook_url_configured {
        format!("Webhook ready ({kind}) — Explorer will POST bundle summary")
    } else {
        "Set LERTIVAINT_CURSOR_AGENT_WEBHOOK_URL (Slack incoming or Linear automation URL). Optional: LERTIVAINT_CURSOR_AGENT_WEBHOOK_KIND=slack|linear|generic".into()
    };
    ShellCursorWebhookPreflight {
        contract: SHELL_CURSOR_AGENT_WEBHOOK_CONTRACT.to_string(),
        webhook_url_configured,
        webhook_kind: kind,
        setup_hint,
    }
}

fn bundle_excerpt(bundle_json: &str, max: usize) -> String {
    if bundle_json.len() > max {
        format!("{}…", &bundle_json[..max])
    } else {
        bundle_json.to_string()
    }
}

pub fn build_webhook_payload(
    kind: &str,
    bundle_json: &str,
    bundle_path: &Path,
    user_goal: Option<&str>,
) -> Value {
    let goal = user_goal
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Lertivaint Explorer operator bundle — parity gaps first.");
    let excerpt = bundle_excerpt(bundle_json, 12_000);
    let path = bundle_path.to_string_lossy();
    match kind {
        "slack" => {
            let text = format!(
                "*Explorer operator* — {goal}\nBundle on Mac: `{path}`\nContract: `{contract}`",
                goal = goal.trim(),
                path = path,
                contract = SHELL_CURSOR_AGENT_WEBHOOK_CONTRACT,
            );
            json!({
                "text": text,
                "blocks": [
                    { "type": "section", "text": { "type": "mrkdwn", "text": text } },
                    { "type": "section", "text": { "type": "mrkdwn", "text": format!("```\n{excerpt}\n```") } },
                ],
            })
        }
        "linear" => json!({
            "contract": SHELL_CURSOR_AGENT_WEBHOOK_CONTRACT,
            "type": "lertivaint-explorer-operator",
            "title": format!("Explorer: {}", goal.trim().chars().take(80).collect::<String>()),
            "description": format!(
                "Goal: {goal}\n\nBundle path: `{path}`\n\n```json\n{excerpt}\n```",
                goal = goal.trim(),
                path = path,
                excerpt = excerpt.trim(),
            ),
        }),
        _ => json!({
            "contract": SHELL_CURSOR_AGENT_WEBHOOK_CONTRACT,
            "webhook_kind": "generic",
            "goal": goal.trim(),
            "bundle_path": path,
            "bundle_excerpt": excerpt.trim(),
        }),
    }
}

fn pick_open_url(ack: &WebhookAck) -> Option<String> {
    ack.open_url
        .clone()
        .or_else(|| ack.url.clone())
        .or_else(|| ack.thread_url.clone())
        .or_else(|| ack.agent_url.clone())
}

pub fn post_cursor_bundle_team_webhook(
    bundle_json: &str,
    bundle_path: &Path,
    user_goal: Option<&str>,
) -> Result<ShellCursorWebhookResult, String> {
    let url = resolve_webhook_url().ok_or(
        "LERTIVAINT_CURSOR_AGENT_WEBHOOK_URL missing. See MAC_EXPLORER_OPERATIONS.md (option C).",
    )?;
    let kind = webhook_kind();
    let payload = build_webhook_payload(&kind, bundle_json, bundle_path, user_goal);
    let payload_chars = payload.to_string().chars().count();
    let mut request = ureq::post(&url).set("Content-Type", "application/json");
    if let Some(token) = webhook_bearer_token() {
        request = request.set("Authorization", &format!("Bearer {token}"));
    }
    let response = request
        .send_string(&payload.to_string())
        .map_err(|e| format!("Webhook POST failed: {e}"))?;
    let http_status = response.status();
    let text = response.into_string().unwrap_or_default();
    if http_status < 200 || http_status >= 300 {
        return Err(format!(
            "Webhook HTTP {http_status}: {}",
            text.chars().take(500).collect::<String>()
        ));
    }
    let open_url = serde_json::from_str::<WebhookAck>(&text)
        .ok()
        .and_then(|ack| pick_open_url(&ack));
    Ok(ShellCursorWebhookResult {
        contract: SHELL_CURSOR_AGENT_WEBHOOK_CONTRACT.to_string(),
        launch_method: format!("team_webhook_{kind}_v1"),
        webhook_kind: kind,
        open_url,
        bundle_path: bundle_path.to_string_lossy().into_owned(),
        payload_chars,
        http_status,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn slack_payload_has_text() {
        let v = build_webhook_payload(
            "slack",
            r#"{"a":1}"#,
            Path::new("/tmp/b.json"),
            Some("ship"),
        );
        assert!(v.get("text").is_some());
    }

    #[test]
    fn generic_contract_field() {
        let v = build_webhook_payload("generic", "{}", Path::new("/x"), None);
        assert_eq!(
            v.get("contract").and_then(|c| c.as_str()),
            Some(SHELL_CURSOR_AGENT_WEBHOOK_CONTRACT)
        );
    }
}
