#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-servicenow.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_SERVICENOW_WEBHOOK;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-servicenow] missing example");
  process.exit(1);
}

const incident = JSON.parse(readFileSync(examplePath, "utf8"));
if (!incident.short_description || !incident.urgency) {
  console.error("[branch-drift-servicenow] example needs short_description + urgency");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-servicenow] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const instanceUrl = process.env.SERVICENOW_INSTANCE_URL;
const webhookSecret = process.env.SERVICENOW_WEBHOOK_SECRET;
if (dryRun || !instanceUrl || !webhookSecret) {
  console.error(
    `[branch-drift-servicenow] dry-run OK — would open incident urgency=${incident.urgency}${instanceUrl && webhookSecret ? "" : " (set SERVICENOW_INSTANCE_URL + SERVICENOW_WEBHOOK_SECRET)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-servicenow] spike: ServiceNow incident payload validated");
