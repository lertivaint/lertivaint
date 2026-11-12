#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-azure-monitor.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_AZURE_MONITOR;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-azure] missing example");
  process.exit(1);
}

const alert = JSON.parse(readFileSync(examplePath, "utf8"));
if (!alert.alertRule || !alert.severity) {
  console.error("[branch-drift-azure] example needs alertRule + severity");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-azure] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const webhookUrl = process.env.AZURE_MONITOR_WEBHOOK_URL;
if (dryRun || !webhookUrl) {
  console.error(
    `[branch-drift-azure] dry-run OK — would POST alertRule=${alert.alertRule} severity=${alert.severity}${webhookUrl ? "" : " (set AZURE_MONITOR_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-azure] spike: Azure Monitor alert payload validated");
