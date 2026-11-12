#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const bridge = readFileSync(
  "crates/lertiva-bridge/src/branch_drift_splunk_saved_search_tag_sync.rs",
  "utf8"
);
if (!bridge.includes("branch_drift_splunk_saved_search_tag_sync_enabled")) {
  console.error("[verify-branch-drift-splunk-saved-search-tag-sync] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-splunk-saved-search-tag-sync.mjs")) {
  console.error("[verify-branch-drift-splunk-saved-search-tag-sync] bridge script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/branch-drift-splunk-saved-search-tag-sync.example.json")) {
  console.error("[verify-branch-drift-splunk-saved-search-tag-sync] example missing");
  process.exit(1);
}

console.log("[verify-branch-drift-splunk-saved-search-tag-sync] OK");
