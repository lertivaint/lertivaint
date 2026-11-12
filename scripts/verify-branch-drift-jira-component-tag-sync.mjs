#!/usr/bin/env node
import { existsSync } from "node:fs";

if (!existsSync("crates/lertiva-bridge/src/branch_drift_jira_component_tag_sync.rs")) {
  console.error("[verify-branch-drift-jira-component-tag-sync] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-jira-component-tag-sync.mjs")) {
  console.error("[verify-branch-drift-jira-component-tag-sync] bridge script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/branch-drift-jira-component-tag-sync.example.json")) {
  console.error("[verify-branch-drift-jira-component-tag-sync] example missing");
  process.exit(1);
}

console.log("[verify-branch-drift-jira-component-tag-sync] OK");
