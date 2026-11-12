#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-victorops-timeline.md",
  "docs/deploy/branch-drift-victorops-timeline.example.json",
  "scripts/bridge-branch-drift-victorops-timeline.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-victorops-timeline] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/branch_drift_victorops_timeline.rs",
  "utf8"
);
if (!bridge.includes("branch_drift_victorops_timeline_enabled")) {
  console.error("[verify-branch-drift-victorops-timeline] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-victorops-timeline] OK");
