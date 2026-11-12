#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-opsgenie-escalation.md",
  "docs/deploy/branch-drift-opsgenie-escalation.example.json",
  "scripts/bridge-branch-drift-opsgenie-escalation.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-opsgenie-escalation] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/branch_drift_opsgenie_escalation.rs",
  "utf8"
);
if (!bridge.includes("branch_drift_opsgenie_escalation_enabled")) {
  console.error("[verify-branch-drift-opsgenie-escalation] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-opsgenie-escalation] OK");
