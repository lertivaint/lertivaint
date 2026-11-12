#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-linear.md",
  "docs/deploy/branch-drift-linear.example.json",
  "scripts/bridge-branch-drift-linear.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-linear] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/branch_drift_linear.rs", "utf8");
if (!bridge.includes("branch_drift_linear_webhook_enabled")) {
  console.error("[verify-branch-drift-linear] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-linear] OK");
