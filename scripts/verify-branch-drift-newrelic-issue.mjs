#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-newrelic-issue.md",
  "docs/deploy/branch-drift-newrelic-issue.example.json",
  "scripts/bridge-branch-drift-newrelic-issue.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-newrelic-issue] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/branch_drift_newrelic_issue.rs", "utf8");
if (!bridge.includes("branch_drift_newrelic_issue_enabled")) {
  console.error("[verify-branch-drift-newrelic-issue] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-newrelic-issue] OK");
