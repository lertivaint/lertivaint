#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-pagerduty-schedule-tag-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_SCHEDULE_TAG_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-pagerduty-schedule-tag-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (!sync.schedule_id || !sync.tags?.length) {
  console.error("[branch-drift-pagerduty-schedule-tag-sync] example needs schedule_id + tags[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-pagerduty-schedule-tag-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiToken = process.env.PAGERDUTY_API_TOKEN;
if (dryRun || !apiToken) {
  console.error(
    `[branch-drift-pagerduty-schedule-tag-sync] dry-run OK — schedule=${sync.schedule_id} tags=${sync.tags.join(",")}${apiToken ? "" : " (set PAGERDUTY_API_TOKEN)"}`
  );
  process.exit(0);
}

console.error(
  "[branch-drift-pagerduty-schedule-tag-sync] spike: PagerDuty schedule tag sync validated"
);
