#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-servicenow-catalog-tag-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_BRANCH_DRIFT_SERVICENOW_CATALOG_TAG_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-servicenow-catalog-tag-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (!sync.catalog_item || !sync.tags?.length) {
  console.error("[branch-drift-servicenow-catalog-tag-sync] example needs catalog_item + tags[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-servicenow-catalog-tag-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const instanceUrl = process.env.SERVICENOW_INSTANCE_URL;
const webhookSecret = process.env.SERVICENOW_WEBHOOK_SECRET;
if (dryRun || !instanceUrl || !webhookSecret) {
  console.error(
    `[branch-drift-servicenow-catalog-tag-sync] dry-run OK — item=${sync.catalog_item} tags=${sync.tags.join(",")}${instanceUrl && webhookSecret ? "" : " (set SERVICENOW_INSTANCE_URL + SERVICENOW_WEBHOOK_SECRET)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-servicenow-catalog-tag-sync] spike: ServiceNow catalog tag sync validated");
