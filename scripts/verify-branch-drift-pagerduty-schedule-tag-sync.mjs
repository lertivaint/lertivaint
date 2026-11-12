#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

if (!existsSync("crates/lertiva-bridge/src/branch_drift_pagerduty_schedule_tag_sync.rs")) {
  console.error("[verify] pagerduty schedule tag sync module missing");
  process.exit(1);
}

const bridge = readFileSync("crates/lertiva-bridge/src/lib.rs", "utf8");
if (!bridge.includes("branch_drift_pagerduty_schedule_tag_sync_enabled")) {
  console.error("[verify] pagerduty schedule tag sync not exported");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-pagerduty-schedule-tag-sync.mjs")) {
  console.error("[verify] bridge script missing");
  process.exit(1);
}

console.log("[verify] branch-drift-pagerduty-schedule-tag-sync OK");
