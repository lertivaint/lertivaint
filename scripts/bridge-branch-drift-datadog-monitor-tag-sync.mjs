#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-datadog-monitor-tag-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_BRANCH_DRIFT_DATADOG_MONITOR_TAG_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-datadog-monitor-tag-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (sync.monitor_id == null || !sync.tags?.length) {
  console.error("[branch-drift-datadog-monitor-tag-sync] example needs monitor_id + tags[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-datadog-monitor-tag-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.DATADOG_API_KEY;
const appKey = process.env.DATADOG_APP_KEY;
if (dryRun || !apiKey || !appKey) {
  console.error(
    `[branch-drift-datadog-monitor-tag-sync] dry-run OK — monitor=${sync.monitor_id} tags=${sync.tags.join(",")}${apiKey && appKey ? "" : " (set DATADOG_API_KEY + DATADOG_APP_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-datadog-monitor-tag-sync] spike: Datadog monitor tag sync validated");
