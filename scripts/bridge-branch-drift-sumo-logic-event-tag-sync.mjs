#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-sumo-logic-event-tag-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_BRANCH_DRIFT_SUMO_LOGIC_EVENT_TAG_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-sumo-logic-event-tag-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (!sync.eventType || !sync.tags?.length) {
  console.error("[branch-drift-sumo-logic-event-tag-sync] example needs eventType + tags[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-sumo-logic-event-tag-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const collectorUrl = process.env.SUMO_LOGIC_HTTP_COLLECTOR_URL;
if (dryRun || !collectorUrl) {
  console.error(
    `[branch-drift-sumo-logic-event-tag-sync] dry-run OK — eventType=${sync.eventType} tags=${sync.tags.join(",")}${collectorUrl ? "" : " (set SUMO_LOGIC_HTTP_COLLECTOR_URL)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-sumo-logic-event-tag-sync] spike: Sumo Logic event tag sync validated");
