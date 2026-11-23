#!/usr/bin/env node
/** Operator Cursor matrix A–E — contracts + hub wiring (repo gate). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const matrix = [
  { id: "A", contract: "shell-cursor-agent-relay-v1", path: "integrations/cursor-agent-relay/README.md" },
  { id: "B", contract: "shell-cursor-agent-github-issue-v1", path: "integrations/cursor-github-issue/README.md" },
  { id: "C", contract: "shell-cursor-agent-webhook-v1", path: "integrations/cursor-team-webhook/README.md" },
  { id: "D", contract: "shell-cursor-mcp-local-v1", path: "integrations/cursor-mcp-local/README.md" },
  { id: "E", contract: "shell-cursor-agent-launch-v1", path: "apps/explorer-desktop/src-tauri/src/cursor_cloud_agent.rs" },
];

for (const row of matrix) {
  const abs = path.join(root, row.path);
  if (!fs.existsSync(abs)) {
    errors.push(`option ${row.id}: missing ${row.path}`);
    continue;
  }
  const text = fs.readFileSync(abs, "utf8");
  if (!text.includes(row.contract)) {
    errors.push(`option ${row.id}: missing ${row.contract} in ${row.path}`);
  }
}

const bridge = path.join(root, "scripts/mcp-local-bridge.mjs");
if (!fs.existsSync(bridge)) {
  errors.push("scripts/mcp-local-bridge.mjs missing (option D sidecar)");
}

if (errors.length) {
  console.error("verify-shell-cursor-operator-matrix: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-shell-developer-cursor-bundle.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-shell-cursor-operator-matrix: ok (A–E)");