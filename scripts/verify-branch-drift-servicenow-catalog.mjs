#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-servicenow-catalog.md",
  "docs/deploy/branch-drift-servicenow-catalog.example.json",
  "scripts/bridge-branch-drift-servicenow-catalog.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-servicenow-catalog] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/branch_drift_servicenow_catalog.rs", "utf8");
if (!bridge.includes("branch_drift_servicenow_catalog_enabled")) {
  console.error("[verify-branch-drift-servicenow-catalog] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-servicenow-catalog] OK");
