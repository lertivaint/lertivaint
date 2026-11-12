#!/usr/bin/env node
import { existsSync } from "node:fs";

if (!existsSync("crates/lertiva-bridge/src/branch_drift_servicenow_catalog_tag_sync.rs")) {
  console.error("[verify-branch-drift-servicenow-catalog-tag-sync] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-servicenow-catalog-tag-sync.mjs")) {
  console.error("[verify-branch-drift-servicenow-catalog-tag-sync] bridge script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/branch-drift-servicenow-catalog-tag-sync.example.json")) {
  console.error("[verify-branch-drift-servicenow-catalog-tag-sync] example missing");
  process.exit(1);
}

console.log("[verify-branch-drift-servicenow-catalog-tag-sync] OK");
