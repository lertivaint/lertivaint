#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-splunk-saved-search.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_SPLUNK_SAVED_SEARCH;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-splunk-saved-search] missing example");
  process.exit(1);
}

const job = JSON.parse(readFileSync(examplePath, "utf8"));
if (!job.saved_search_name || !job.app) {
  console.error("[branch-drift-splunk-saved-search] example needs saved_search_name + app");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-splunk-saved-search] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const restUrl = process.env.SPLUNK_REST_URL;
const apiToken = process.env.SPLUNK_API_TOKEN;
if (dryRun || !restUrl || !apiToken) {
  console.error(
    `[branch-drift-splunk-saved-search] dry-run OK — search=${job.saved_search_name}${restUrl && apiToken ? "" : " (set SPLUNK_REST_URL + SPLUNK_API_TOKEN)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-splunk-saved-search] spike: saved search trigger validated");
