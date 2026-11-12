#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-victorops.md",
  "docs/deploy/branch-drift-victorops.example.json",
  "scripts/bridge-branch-drift-victorops.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-victorops] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/branch_drift_victorops.rs", "utf8");
if (!bridge.includes("branch_drift_victorops_route_enabled")) {
  console.error("[verify-branch-drift-victorops] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-victorops] OK");
