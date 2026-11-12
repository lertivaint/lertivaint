#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-newrelic-events.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_NEWRELIC_EVENTS;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-newrelic] missing example");
  process.exit(1);
}

const payload = JSON.parse(readFileSync(examplePath, "utf8"));
if (!payload.eventType || !payload.service) {
  console.error("[branch-drift-newrelic] example needs eventType + service");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-newrelic] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const insertKey = process.env.NEW_RELIC_INSERT_KEY;
if (dryRun || !insertKey) {
  console.error(
    `[branch-drift-newrelic] dry-run OK — would POST eventType=${payload.eventType}${insertKey ? "" : " (set NEW_RELIC_INSERT_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-newrelic] spike: New Relic event payload validated");
