#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-incidentio-timeline-note.md",
  "docs/deploy/branch-drift-incidentio-timeline-note.example.json",
  "scripts/bridge-branch-drift-incidentio-timeline-note.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-incidentio-timeline-note] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/branch_drift_incidentio_timeline_note.rs",
  "utf8"
);
if (!bridge.includes("branch_drift_incidentio_timeline_note_enabled")) {
  console.error("[verify-branch-drift-incidentio-timeline-note] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-incidentio-timeline-note] OK");
