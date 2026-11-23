//! Option B — post developer bundle to a private GitHub issue (PAT). Cloud Agent can subscribe to the issue.

use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::Path;

pub const SHELL_CURSOR_AGENT_GITHUB_ISSUE_CONTRACT: &str = "shell-cursor-agent-github-issue-v1";
const DEFAULT_GITHUB_REPO: &str = "lertivaint/lertivaint";

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellCursorGithubIssuePreflight {
    pub contract: String,
    pub github_pat_configured: bool,
    pub github_issue_configured: bool,
    pub github_repo: String,
    pub github_issue_number: Option<u64>,
    pub setup_hint: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ShellCursorGithubIssueResult {
    pub contract: String,
    pub launch_method: String,
    pub issue_url: String,
    pub comment_url: Option<String>,
    pub comment_id: Option<u64>,
    pub bundle_path: String,
    pub body_chars: usize,
}

#[derive(Deserialize)]
struct IssueCommentResponse {
    id: u64,
    html_url: String,
}

fn resolve_github_pat() -> Option<String> {
    if let Ok(pat) = std::env::var("LERTIVAINT_GITHUB_PAT") {
        let trimmed = pat.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    if let Ok(path) = std::env::var("LERTIVAINT_GITHUB_PAT_FILE") {
        let path = Path::new(path.trim());
        if path.is_file() {
            if let Ok(text) = std::fs::read_to_string(path) {
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
    }
    None
}

fn github_repo_slug() -> String {
    std::env::var("LERTIVAINT_CURSOR_AGENT_GITHUB_REPO")
        .unwrap_or_else(|_| DEFAULT_GITHUB_REPO.to_string())
}

fn github_issue_number() -> Option<u64> {
    std::env::var("LERTIVAINT_CURSOR_AGENT_GITHUB_ISSUE")
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .filter(|&n| n > 0)
}

pub fn github_issue_preflight() -> ShellCursorGithubIssuePreflight {
    let github_pat_configured = resolve_github_pat().is_some();
    let github_issue_number = github_issue_number();
    let github_issue_configured = github_issue_number.is_some();
    let github_repo = github_repo_slug();
    let setup_hint = if github_pat_configured && github_issue_configured {
        format!(
            "Ready — will comment on {github_repo}#{}",
            github_issue_number.unwrap_or(0)
        )
    } else if !github_pat_configured {
        "Set LERTIVAINT_GITHUB_PAT or LERTIVAINT_GITHUB_PAT_FILE (repo Issues: read/write).".into()
    } else {
        "Set LERTIVAINT_CURSOR_AGENT_GITHUB_ISSUE to the operator issue number.".into()
    };
    ShellCursorGithubIssuePreflight {
        contract: SHELL_CURSOR_AGENT_GITHUB_ISSUE_CONTRACT.to_string(),
        github_pat_configured,
        github_issue_configured,
        github_repo: github_repo.clone(),
        github_issue_number,
        setup_hint,
    }
}

fn parse_owner_repo(slug: &str) -> Result<(&str, &str), String> {
    let mut parts = slug.split('/');
    let owner = parts
        .next()
        .filter(|s| !s.is_empty())
        .ok_or("LERTIVAINT_CURSOR_AGENT_GITHUB_REPO must be owner/repo")?;
    let repo = parts
        .next()
        .filter(|s| !s.is_empty())
        .ok_or("LERTIVAINT_CURSOR_AGENT_GITHUB_REPO must be owner/repo")?;
    Ok((owner, repo))
}

pub fn build_github_issue_comment_body(
    bundle_json: &str,
    bundle_path: &Path,
    user_goal: Option<&str>,
) -> String {
    let goal = user_goal
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Continue Lertivaint Explorer Mac operator backlog from the bundle below (parity gaps first).");
    let excerpt = if bundle_json.len() > 60_000 {
        format!(
            "{}…\n\n_(truncated for GitHub; full JSON at `{}` on operator Mac)_",
            &bundle_json[..60_000],
            bundle_path.display()
        )
    } else {
        bundle_json.to_string()
    };
    format!(
        "<!-- {contract} -->\n\
@cursor\n\n\
**Operator goal:** {goal}\n\n\
Bundle path on Mac: `{path}`\n\n\
<details><summary>Developer bundle JSON</summary>\n\n\
```json\n{excerpt}\n```\n\n\
</details>\n",
        contract = SHELL_CURSOR_AGENT_GITHUB_ISSUE_CONTRACT,
        goal = goal.trim(),
        path = bundle_path.display(),
        excerpt = excerpt.trim(),
    )
}

pub fn post_cursor_bundle_github_issue(
    bundle_json: &str,
    bundle_path: &Path,
    user_goal: Option<&str>,
) -> Result<ShellCursorGithubIssueResult, String> {
    let pat = resolve_github_pat().ok_or(
        "LERTIVAINT_GITHUB_PAT missing. See MAC_EXPLORER_OPERATIONS.md (option B).",
    )?;
    let issue = github_issue_number().ok_or(
        "LERTIVAINT_CURSOR_AGENT_GITHUB_ISSUE missing (numeric issue id).",
    )?;
    let repo_slug = github_repo_slug();
    let (owner, repo) = parse_owner_repo(&repo_slug)?;
    let body = build_github_issue_comment_body(bundle_json, bundle_path, user_goal);
    let body_chars = body.chars().count();
    let url = format!("https://api.github.com/repos/{owner}/{repo}/issues/{issue}/comments");
    let payload = json!({ "body": body });
    let response = ureq::post(&url)
        .set("Authorization", &format!("Bearer {pat}"))
        .set("Accept", "application/vnd.github+json")
        .set("X-GitHub-Api-Version", "2022-11-28")
        .set("User-Agent", "Lertivaint-Explorer")
        .set("Content-Type", "application/json")
        .send_string(&payload.to_string())
        .map_err(|e| format!("GitHub API request failed: {e}"))?;
    let status = response.status();
    let text = response
        .into_string()
        .map_err(|e| format!("GitHub API response: {e}"))?;
    if status != 200 && status != 201 {
        return Err(format!(
            "GitHub API HTTP {status}: {}",
            text.chars().take(500).collect::<String>()
        ));
    }
    let parsed: IssueCommentResponse =
        serde_json::from_str(&text).map_err(|e| format!("GitHub JSON: {e}"))?;
    let issue_url = format!("https://github.com/{owner}/{repo}/issues/{issue}");
    Ok(ShellCursorGithubIssueResult {
        contract: SHELL_CURSOR_AGENT_GITHUB_ISSUE_CONTRACT.to_string(),
        launch_method: "github_issue_comment_v1".into(),
        issue_url,
        comment_url: Some(parsed.html_url),
        comment_id: Some(parsed.id),
        bundle_path: bundle_path.to_string_lossy().into_owned(),
        body_chars,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn comment_includes_contract_marker() {
        let body = build_github_issue_comment_body(r#"{"x":1}"#, Path::new("/tmp/b.json"), None);
        assert!(body.contains(SHELL_CURSOR_AGENT_GITHUB_ISSUE_CONTRACT));
        assert!(body.contains("@cursor"));
    }
}