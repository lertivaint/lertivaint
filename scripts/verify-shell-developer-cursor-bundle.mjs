#!/usr/bin/env node
/** Cursor Cloud Agent operatör paketi — kabuk export + verify zinciri. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const cursorAgent = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/cursor_cloud_agent.rs"),
  "utf8",
);
const boot = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-fluidity-diag-boot.js"),
  "utf8",
);

const required = [
  'SHELL_DEVELOPER_CURSOR_BUNDLE_CONTRACT: &str = "shell-developer-cursor-bundle-v1"',
  "fn shell_developer_cursor_bundle",
  "fn shell_export_developer_cursor_bundle_json",
  "explorer-developer-cursor-bundle-last.json",
  "devtools-console-readonly",
  "renderer-exited-concurrent-smoke",
  "mac-osr-tab-sync-signoff",
  "explorer-osr-tab-sync.json",
  "explorer-osr-daily-driver-signoff-last.json",
  "parity_gaps",
  "verify_commands",
  "fn shell_cursor_agent_preflight",
  "fn shell_launch_cursor_cloud_agent",
];

for (const needle of required) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}

if (!lib.includes("mod cursor_cloud_agent")) {
  errors.push("lib.rs: missing mod cursor_cloud_agent");
}
if (!cursorAgent.includes('SHELL_CURSOR_AGENT_LAUNCH_CONTRACT: &str = "shell-cursor-agent-launch-v1"')) {
  errors.push("cursor_cloud_agent.rs: missing launch contract");
}
if (!cursorAgent.includes('SHELL_CURSOR_AGENT_RELAY_CONTRACT: &str = "shell-cursor-agent-relay-v1"')) {
  errors.push("cursor_cloud_agent.rs: missing relay contract");
}
if (!cursorAgent.includes("LERTIVAINT_CURSOR_AGENT_RELAY_URL")) {
  errors.push("cursor_cloud_agent.rs: missing relay env");
}
const relayDoc = path.join(root, "integrations/cursor-agent-relay/README.md");
if (!fs.existsSync(relayDoc) || !fs.readFileSync(relayDoc, "utf8").includes("shell-cursor-agent-relay-v1")) {
  errors.push("integrations/cursor-agent-relay/README.md: relay contract");
}
const githubIssueRs = path.join(root, "apps/explorer-desktop/src-tauri/src/cursor_github_issue.rs");
if (!fs.existsSync(githubIssueRs)) {
  errors.push("cursor_github_issue.rs: missing");
} else {
  const gh = fs.readFileSync(githubIssueRs, "utf8");
  if (!gh.includes("shell-cursor-agent-github-issue-v1")) {
    errors.push("cursor_github_issue.rs: missing github issue contract");
  }
}
const githubDoc = path.join(root, "integrations/cursor-github-issue/README.md");
if (!fs.existsSync(githubDoc)) {
  errors.push("integrations/cursor-github-issue/README.md: missing");
}
const webhookRs = path.join(root, "apps/explorer-desktop/src-tauri/src/cursor_team_webhook.rs");
if (!fs.existsSync(webhookRs)) {
  errors.push("cursor_team_webhook.rs: missing");
} else if (!fs.readFileSync(webhookRs, "utf8").includes("shell-cursor-agent-webhook-v1")) {
  errors.push("cursor_team_webhook.rs: webhook contract");
}
if (!fs.existsSync(path.join(root, "integrations/cursor-team-webhook/README.md"))) {
  errors.push("integrations/cursor-team-webhook/README.md: missing");
}
const mcpRs = path.join(root, "apps/explorer-desktop/src-tauri/src/cursor_mcp_local.rs");
if (!fs.existsSync(mcpRs) || !fs.readFileSync(mcpRs, "utf8").includes("shell-cursor-mcp-local-v1")) {
  errors.push("cursor_mcp_local.rs: contract");
}

if (!boot.includes("shell_export_developer_cursor_bundle_json")) {
  errors.push("shell-fluidity-diag-boot.js: cursor bundle invoke");
}
if (!fs.existsSync(path.join(root, "scripts/mcp-local-bridge.mjs"))) {
  errors.push("scripts/mcp-local-bridge.mjs missing");
}

if (errors.length) {
  console.error("verify-shell-developer-cursor-bundle: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
execSync("node scripts/verify-shell-developer-hub.mjs", { stdio: "inherit", cwd: root });

console.log("verify-shell-developer-cursor-bundle: ok");