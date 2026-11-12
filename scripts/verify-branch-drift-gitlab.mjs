#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-gitlab.md",
  "docs/deploy/branch-drift-gitlab.example.json",
  "scripts/bridge-branch-drift-gitlab.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-gitlab] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/branch_drift_gitlab.rs", "utf8");
if (!bridge.includes("branch_drift_gitlab_issue_enabled")) {
  console.error("[verify-branch-drift-gitlab] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-gitlab] OK");
