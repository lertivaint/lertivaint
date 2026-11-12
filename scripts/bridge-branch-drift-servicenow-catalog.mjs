#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-servicenow-catalog.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_SERVICENOW_CATALOG_TASK;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-servicenow-catalog] missing example");
  process.exit(1);
}

const task = JSON.parse(readFileSync(examplePath, "utf8"));
if (!task.short_description || !task.catalog_item) {
  console.error("[branch-drift-servicenow-catalog] example needs short_description + catalog_item");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-servicenow-catalog] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const instanceUrl = process.env.SERVICENOW_INSTANCE_URL;
const webhookSecret = process.env.SERVICENOW_WEBHOOK_SECRET;
if (dryRun || !instanceUrl || !webhookSecret) {
  console.error(
    `[branch-drift-servicenow-catalog] dry-run OK — item=${task.catalog_item}${instanceUrl && webhookSecret ? "" : " (set SERVICENOW_INSTANCE_URL + SERVICENOW_WEBHOOK_SECRET)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-servicenow-catalog] spike: catalog task payload validated");
