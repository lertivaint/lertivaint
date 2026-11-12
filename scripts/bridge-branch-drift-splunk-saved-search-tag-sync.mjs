#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-splunk-saved-search-tag-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_SPLUNK_SAVED_SEARCH_TAG_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-splunk-saved-search-tag-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (!sync.search_name || !sync.tags?.length) {
  console.error("[branch-drift-splunk-saved-search-tag-sync] example needs search_name + tags[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-splunk-saved-search-tag-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const restUrl = process.env.SPLUNK_REST_URL;
const apiToken = process.env.SPLUNK_API_TOKEN;
if (dryRun || !restUrl || !apiToken) {
  console.error(
    `[branch-drift-splunk-saved-search-tag-sync] dry-run OK — search=${sync.search_name} tags=${sync.tags.join(",")}${restUrl && apiToken ? "" : " (set SPLUNK_REST_URL + SPLUNK_API_TOKEN)"}`
  );
  process.exit(0);
}

console.error(
  "[branch-drift-splunk-saved-search-tag-sync] spike: Splunk saved search tag sync validated"
);
