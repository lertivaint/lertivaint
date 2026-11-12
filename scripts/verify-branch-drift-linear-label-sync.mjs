#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-linear-label-sync.md",
  "docs/deploy/branch-drift-linear-label-sync.example.json",
  "scripts/bridge-branch-drift-linear-label-sync.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-linear-label-sync] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/branch_drift_linear_label_sync.rs", "utf8");
if (!bridge.includes("branch_drift_linear_label_sync_enabled")) {
  console.error("[verify-branch-drift-linear-label-sync] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-linear-label-sync] OK");
