#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-pagerduty-schedule.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_SCHEDULE_OVERRIDE;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-pagerduty-schedule] missing example");
  process.exit(1);
}

const override = JSON.parse(readFileSync(examplePath, "utf8"));
if (!override.schedule_id || !override.escalation_level) {
  console.error("[branch-drift-pagerduty-schedule] example needs schedule_id + escalation_level");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-pagerduty-schedule] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const routingKey = process.env.PAGERDUTY_ROUTING_KEY;
if (dryRun || !routingKey) {
  console.error(
    `[branch-drift-pagerduty-schedule] dry-run OK — schedule=${override.schedule_id} level=${override.escalation_level}${routingKey ? "" : " (set PAGERDUTY_ROUTING_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-pagerduty-schedule] spike: schedule override payload validated");
