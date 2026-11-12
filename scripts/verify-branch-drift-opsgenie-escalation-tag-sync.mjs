#!/usr/bin/env node
import { existsSync } from "node:fs";

if (!existsSync("crates/lertiva-bridge/src/branch_drift_opsgenie_escalation_tag_sync.rs")) {
  console.error("[verify-branch-drift-opsgenie-escalation-tag-sync] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-opsgenie-escalation-tag-sync.mjs")) {
  console.error("[verify-branch-drift-opsgenie-escalation-tag-sync] bridge script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/branch-drift-opsgenie-escalation-tag-sync.example.json")) {
  console.error("[verify-branch-drift-opsgenie-escalation-tag-sync] example missing");
  process.exit(1);
}

console.log("[verify-branch-drift-opsgenie-escalation-tag-sync] OK");
