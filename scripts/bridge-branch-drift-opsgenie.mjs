#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-opsgenie.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_OPSGENIE_BRIDGE;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-opsgenie] missing example");
  process.exit(1);
}

const alert = JSON.parse(readFileSync(examplePath, "utf8"));
if (!alert.message || !alert.alias) {
  console.error("[branch-drift-opsgenie] example needs message + alias");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-opsgenie] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.OPSGENIE_API_KEY;
if (dryRun || !apiKey) {
  console.error(
    `[branch-drift-opsgenie] dry-run OK — would create alert priority=${alert.priority ?? "P3"}${apiKey ? "" : " (set OPSGENIE_API_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-opsgenie] spike: Opsgenie alert payload validated");
