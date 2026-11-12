#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-pagerduty-schedule.md",
  "docs/deploy/branch-drift-pagerduty-schedule.example.json",
  "scripts/bridge-branch-drift-pagerduty-schedule.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-pagerduty-schedule] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/branch_drift_pagerduty_schedule.rs",
  "utf8"
);
if (!bridge.includes("branch_drift_pagerduty_schedule_override_enabled")) {
  console.error("[verify-branch-drift-pagerduty-schedule] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-pagerduty-schedule] OK");
