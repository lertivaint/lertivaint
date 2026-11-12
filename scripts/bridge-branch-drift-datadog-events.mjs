#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-datadog-events.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_DATADOG_EVENTS;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-datadog] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.title || !event.alert_type) {
  console.error("[branch-drift-datadog] example needs title + alert_type");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-datadog] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.DATADOG_API_KEY;
if (dryRun || !apiKey) {
  console.error(
    `[branch-drift-datadog] dry-run OK — would POST Events API alert_type=${event.alert_type}${apiKey ? "" : " (set DATADOG_API_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-datadog] spike: Datadog event payload validated");
