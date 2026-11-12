#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-incidentio.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_INCIDENTIO_WEBHOOK;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-incidentio] missing example");
  process.exit(1);
}

const payload = JSON.parse(readFileSync(examplePath, "utf8"));
if (!payload.title || !payload.severity) {
  console.error("[branch-drift-incidentio] example needs title + severity");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-incidentio] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const webhookUrl = process.env.INCIDENT_IO_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[branch-drift-incidentio] dry-run OK — would POST alert severity=${payload.severity}${webhookUrl ? "" : " (set INCIDENT_IO_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-incidentio] spike: incident.io webhook payload validated");
