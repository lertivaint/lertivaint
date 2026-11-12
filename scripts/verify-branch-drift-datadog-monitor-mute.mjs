#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-datadog-monitor-mute.md",
  "docs/deploy/branch-drift-datadog-monitor-mute.example.json",
  "scripts/bridge-branch-drift-datadog-monitor-mute.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-datadog-monitor-mute] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/branch_drift_datadog_monitor_mute.rs",
  "utf8"
);
if (!bridge.includes("branch_drift_datadog_monitor_mute_enabled")) {
  console.error("[verify-branch-drift-datadog-monitor-mute] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-datadog-monitor-mute] OK");
