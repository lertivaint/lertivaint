#!/usr/bin/env node
import { existsSync } from "node:fs";

if (!existsSync("crates/lertiva-bridge/src/branch_drift_xmatters_note_tag_sync.rs")) {
  console.error("[verify-branch-drift-xmatters-note-tag-sync] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-xmatters-note-tag-sync.mjs")) {
  console.error("[verify-branch-drift-xmatters-note-tag-sync] bridge script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/branch-drift-xmatters-note-tag-sync.example.json")) {
  console.error("[verify-branch-drift-xmatters-note-tag-sync] example missing");
  process.exit(1);
}

console.log("[verify-branch-drift-xmatters-note-tag-sync] OK");
