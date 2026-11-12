#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-jira.md",
  "docs/deploy/branch-drift-jira.example.json",
  "scripts/bridge-branch-drift-jira.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-jira] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/branch_drift_jira.rs", "utf8");
if (!bridge.includes("branch_drift_jira_issue_enabled")) {
  console.error("[verify-branch-drift-jira] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-jira] OK");
