#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-datadog-monitor-mute.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_DATADOG_MONITOR_MUTE;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-datadog-monitor-mute] missing example");
  process.exit(1);
}

const mute = JSON.parse(readFileSync(examplePath, "utf8"));
if (!mute.monitor_id || mute.mute_hours == null) {
  console.error("[branch-drift-datadog-monitor-mute] example needs monitor_id + mute_hours");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-datadog-monitor-mute] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.DATADOG_API_KEY;
const appKey = process.env.DATADOG_APP_KEY;
if (dryRun || !apiKey || !appKey) {
  console.error(
    `[branch-drift-datadog-monitor-mute] dry-run OK — monitor=${mute.monitor_id}${apiKey && appKey ? "" : " (set DATADOG_API_KEY + DATADOG_APP_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-datadog-monitor-mute] spike: monitor mute payload validated");
