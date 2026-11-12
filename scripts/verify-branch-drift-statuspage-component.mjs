#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-statuspage-component.md",
  "docs/deploy/branch-drift-statuspage-component.example.json",
  "scripts/bridge-branch-drift-statuspage-component.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-statuspage-component] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/branch_drift_statuspage_component.rs",
  "utf8"
);
if (!bridge.includes("branch_drift_statuspage_component_enabled")) {
  console.error("[verify-branch-drift-statuspage-component] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-statuspage-component] OK");
