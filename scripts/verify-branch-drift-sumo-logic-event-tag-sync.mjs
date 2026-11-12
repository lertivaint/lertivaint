#!/usr/bin/env node
import { existsSync } from "node:fs";

if (!existsSync("crates/lertiva-bridge/src/branch_drift_sumo_logic_event_tag_sync.rs")) {
  console.error("[verify-branch-drift-sumo-logic-event-tag-sync] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-sumo-logic-event-tag-sync.mjs")) {
  console.error("[verify-branch-drift-sumo-logic-event-tag-sync] bridge script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/branch-drift-sumo-logic-event-tag-sync.example.json")) {
  console.error("[verify-branch-drift-sumo-logic-event-tag-sync] example missing");
  process.exit(1);
}

console.log("[verify-branch-drift-sumo-logic-event-tag-sync] OK");
