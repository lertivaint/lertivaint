#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-servicenow.md",
  "docs/deploy/branch-drift-servicenow.example.json",
  "scripts/bridge-branch-drift-servicenow.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-servicenow] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/branch_drift_servicenow.rs", "utf8");
if (!bridge.includes("branch_drift_servicenow_webhook_enabled")) {
  console.error("[verify-branch-drift-servicenow] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-servicenow] OK");
