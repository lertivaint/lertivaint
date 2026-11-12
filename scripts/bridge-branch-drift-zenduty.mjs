#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-zenduty.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_ZENDUTY_WEBHOOK;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-zenduty] missing example");
  process.exit(1);
}

const alert = JSON.parse(readFileSync(examplePath, "utf8"));
if (!alert.message || !alert.summary) {
  console.error("[branch-drift-zenduty] example needs message + summary");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-zenduty] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const integrationKey = process.env.ZENDUTY_INTEGRATION_KEY;
if (dryRun || !integrationKey) {
  console.error(
    `[branch-drift-zenduty] dry-run OK — would open alert summary=${alert.summary}${integrationKey ? "" : " (set ZENDUTY_INTEGRATION_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-zenduty] spike: Zenduty alert payload validated");
