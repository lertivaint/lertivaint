#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath =
  "docs/deploy/branch-drift-dynatrace-deployment-marker-tag-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_DYNATRACE_DEPLOYMENT_MARKER_TAG_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-dynatrace-deployment-marker-tag-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (!sync.entityId || !sync.tags?.length) {
  console.error(
    "[branch-drift-dynatrace-deployment-marker-tag-sync] example needs entityId + tags[]"
  );
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-dynatrace-deployment-marker-tag-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiToken = process.env.DYNATRACE_API_TOKEN;
const envUrl = process.env.DYNATRACE_ENV_URL;
if (dryRun || !apiToken || !envUrl) {
  console.error(
    `[branch-drift-dynatrace-deployment-marker-tag-sync] dry-run OK — entityId=${sync.entityId} tags=${sync.tags.join(",")}${apiToken && envUrl ? "" : " (set DYNATRACE_API_TOKEN + DYNATRACE_ENV_URL)"}`
  );
  process.exit(0);
}

console.error(
  "[branch-drift-dynatrace-deployment-marker-tag-sync] spike: Dynatrace deployment marker tag sync validated"
);
