#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-zenduty-oncall-override.md",
  "docs/deploy/branch-drift-zenduty-oncall-override.example.json",
  "scripts/bridge-branch-drift-zenduty-oncall-override.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-zenduty-oncall-override] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/branch_drift_zenduty_oncall_override.rs",
  "utf8"
);
if (!bridge.includes("branch_drift_zenduty_oncall_override_enabled")) {
  console.error("[verify-branch-drift-zenduty-oncall-override] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-zenduty-oncall-override] OK");
