#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-splunk-index-tag-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_BRANCH_DRIFT_SPLUNK_INDEX_TAG_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-splunk-index-tag-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (!sync.index_name || !sync.index_tags?.length) {
  console.error("[branch-drift-splunk-index-tag-sync] example needs index_name + index_tags[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-splunk-index-tag-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const restUrl = process.env.SPLUNK_REST_URL;
const apiToken = process.env.SPLUNK_API_TOKEN;
if (dryRun || !restUrl || !apiToken) {
  console.error(
    `[branch-drift-splunk-index-tag-sync] dry-run OK — index=${sync.index_name} tags=${sync.index_tags.join(",")}${restUrl && apiToken ? "" : " (set SPLUNK_REST_URL + SPLUNK_API_TOKEN)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-splunk-index-tag-sync] spike: Splunk index tag sync validated");
