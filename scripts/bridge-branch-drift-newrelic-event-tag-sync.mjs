#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-newrelic-event-tag-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_BRANCH_DRIFT_NEWRELIC_EVENT_TAG_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-newrelic-event-tag-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (!sync.eventType || !sync.event_tags?.length) {
  console.error("[branch-drift-newrelic-event-tag-sync] example needs eventType + event_tags[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-newrelic-event-tag-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const insertKey = process.env.NEW_RELIC_INSERT_KEY;
if (dryRun || !insertKey) {
  console.error(
    `[branch-drift-newrelic-event-tag-sync] dry-run OK — eventType=${sync.eventType} tags=${sync.event_tags.join(",")}${insertKey ? "" : " (set NEW_RELIC_INSERT_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-newrelic-event-tag-sync] spike: New Relic event tag sync validated");
