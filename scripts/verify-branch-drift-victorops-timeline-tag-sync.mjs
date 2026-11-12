#!/usr/bin/env node
import { existsSync } from "node:fs";

if (!existsSync("crates/lertiva-bridge/src/branch_drift_victorops_timeline_tag_sync.rs")) {
  console.error("[verify-branch-drift-victorops-timeline-tag-sync] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-victorops-timeline-tag-sync.mjs")) {
  console.error("[verify-branch-drift-victorops-timeline-tag-sync] bridge script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/branch-drift-victorops-timeline-tag-sync.example.json")) {
  console.error("[verify-branch-drift-victorops-timeline-tag-sync] example missing");
  process.exit(1);
}

console.log("[verify-branch-drift-victorops-timeline-tag-sync] OK");
