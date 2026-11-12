#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-xmatters.md",
  "docs/deploy/branch-drift-xmatters.example.json",
  "scripts/bridge-branch-drift-xmatters.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-xmatters] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/branch_drift_xmatters.rs", "utf8");
if (!bridge.includes("branch_drift_xmatters_route_enabled")) {
  console.error("[verify-branch-drift-xmatters] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-xmatters] OK");
