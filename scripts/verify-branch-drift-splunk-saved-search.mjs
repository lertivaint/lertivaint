#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-splunk-saved-search.md",
  "docs/deploy/branch-drift-splunk-saved-search.example.json",
  "scripts/bridge-branch-drift-splunk-saved-search.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-splunk-saved-search] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/branch_drift_splunk_saved_search.rs",
  "utf8"
);
if (!bridge.includes("branch_drift_splunk_saved_search_enabled")) {
  console.error("[verify-branch-drift-splunk-saved-search] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-splunk-saved-search] OK");
