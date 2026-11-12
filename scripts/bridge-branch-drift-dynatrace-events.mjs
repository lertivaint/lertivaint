#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-dynatrace-events.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_DYNATRACE_EVENTS;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-dynatrace] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.eventType || !event.title) {
  console.error("[branch-drift-dynatrace] example needs eventType + title");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-dynatrace] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiToken = process.env.DYNATRACE_API_TOKEN;
const envUrl = process.env.DYNATRACE_ENV_URL;
if (dryRun || !apiToken || !envUrl) {
  console.error(
    `[branch-drift-dynatrace] dry-run OK — would ingest eventType=${event.eventType}${apiToken && envUrl ? "" : " (set DYNATRACE_API_TOKEN + DYNATRACE_ENV_URL)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-dynatrace] spike: Dynatrace event payload validated");
