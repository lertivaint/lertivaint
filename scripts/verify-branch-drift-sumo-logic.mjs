#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const paths = [
  "docs/deploy/branch-drift-sumo-logic.md",
  "docs/deploy/branch-drift-sumo-logic.example.json",
  "scripts/bridge-branch-drift-sumo-logic.mjs",
];

for (const p of paths) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-sumo] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/branch_drift_sumo.rs", "utf8");
if (!bridge.includes("branch_drift_sumo_logic_enabled")) {
  console.error("[verify-branch-drift-sumo] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-sumo] OK");
