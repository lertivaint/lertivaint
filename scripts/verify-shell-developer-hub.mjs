#!/usr/bin/env node
/** Ayarlar → Geliştirici hub (CPF-8 operatör yüzeyi). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const html = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/index.html"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);

const required = [
  'SHELL_DEVELOPER_HUB_CONTRACT: &str = "shell-developer-hub-v1"',
  "fn shell_developer_hub_status",
  "fn build_shell_developer_hub_status",
];

for (const needle of required) {
  if (!lib.includes(needle)) errors.push(`lib.rs: missing ${needle}`);
}

if (!html.includes('data-shell-developer-hub-contract="shell-developer-hub-v1"')) {
  errors.push("index.html: developer hub contract");
}
if (!html.includes("shell-settings-operator-gate")) {
  errors.push("index.html: operator surface gate (premium toggle visible)");
}
if (!html.includes("id=\"shell-developer-hub-refresh\"")) {
  errors.push("index.html: hub refresh button");
}
if (!html.includes("id=\"shell-developer-hub-export-devtools\"")) {
  errors.push("index.html: hub devtools export button");
}
if (!html.includes("id=\"shell-developer-hub-export-sandbox\"")) {
  errors.push("index.html: hub sandbox export button");
}
if (!shellChrome.includes("shell_export_devtools_parity_status_json")) {
  errors.push("shell-chrome.js: hub devtools export invoke");
}
if (!shellChrome.includes("shell_export_sandbox_parity_status_json")) {
  errors.push("shell-chrome.js: hub sandbox export invoke");
}
if (!lib.includes("cpf5-sandbox-status-last.json") || !lib.includes("cpf3-fluidity-status-last.json")) {
  errors.push("lib.rs: operator parity export includes cpf5 + cpf3 json paths");
}
for (const status of [
  "cpf6-web-compat-status-last.json",
  "cpf7-extensions-status-last.json",
  "cpf9-sync-status-last.json",
]) {
  if (!lib.includes(status)) {
    errors.push(`lib.rs: operator parity export includes ${status}`);
  }
}
if (!html.includes("id=\"shell-developer-hub-cursor-launch\"")) {
  errors.push("index.html: hub cursor launch button");
}
if (!html.includes("id=\"shell-developer-hub-cursor-goal\"")) {
  errors.push("index.html: hub cursor goal textarea");
}
if (!html.includes("id=\"shell-developer-hub-github-issue\"")) {
  errors.push("index.html: hub github issue button");
}
if (!lib.includes("fn shell_post_cursor_bundle_github_issue")) {
  errors.push("lib.rs: shell_post_cursor_bundle_github_issue");
}
if (!html.includes("id=\"shell-developer-hub-team-webhook\"")) {
  errors.push("index.html: hub team webhook button");
}
if (!lib.includes("fn shell_post_cursor_bundle_team_webhook")) {
  errors.push("lib.rs: shell_post_cursor_bundle_team_webhook");
}
if (!html.includes("id=\"shell-developer-hub-mcp-local\"")) {
  errors.push("index.html: hub mcp local button");
}
if (!lib.includes("fn shell_forward_bundle_mcp_local")) {
  errors.push("lib.rs: shell_forward_bundle_mcp_local");
}
if (!lib.includes("fn shell_launch_cursor_cloud_agent")) {
  errors.push("lib.rs: shell_launch_cursor_cloud_agent");
}
if (!lib.includes("fn shell_developer_surface_env_unlock")) {
  errors.push("lib.rs: shell_developer_surface_env_unlock");
}
if (!lib.includes("fn shell_export_operator_parity_json_files")) {
  errors.push("lib.rs: shell_export_operator_parity_json_files");
}
if (!lib.includes("LERTIVAINT_OPERATOR_EXPORT_ON_BOOT")) {
  errors.push("lib.rs: operator export on boot env");
}
if (!lib.includes("export_operator_parity_json_cli")) {
  errors.push("lib.rs: export_operator_parity_json_cli");
}
const mainRs = fs.readFileSync(path.join(root, "apps/explorer-desktop/src-tauri/src/main.rs"), "utf8");
if (!mainRs.includes("--export-operator-parity-json")) {
  errors.push("main.rs: --export-operator-parity-json CLI");
}

if (!mainJs.includes("initShellDeveloperHub")) {
  errors.push("main.js: initShellDeveloperHub");
}
if (!shellChrome.includes("export function initShellDeveloperHub")) {
  errors.push("shell-chrome.js: initShellDeveloperHub");
}
if (!shellChrome.includes("const invoke = shellTauriInvoke")) {
  errors.push("shell-chrome.js: module invoke binding (hub export)");
}

if (errors.length) {
  console.error("verify-shell-developer-hub: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-shell-developer-hub: ok");