#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-xmatters-note.md",
  "docs/deploy/branch-drift-xmatters-note.example.json",
  "scripts/bridge-branch-drift-xmatters-note.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-xmatters-note] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/branch_drift_xmatters_note.rs", "utf8");
if (!bridge.includes("branch_drift_xmatters_bridge_note_enabled")) {
  console.error("[verify-branch-drift-xmatters-note] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-xmatters-note] OK");
