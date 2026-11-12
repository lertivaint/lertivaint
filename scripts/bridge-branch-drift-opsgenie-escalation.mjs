#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-opsgenie-escalation.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_OPSGENIE_ESCALATION;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-opsgenie-escalation] missing example");
  process.exit(1);
}

const escalation = JSON.parse(readFileSync(examplePath, "utf8"));
if (!escalation.name || !escalation.rules) {
  console.error("[branch-drift-opsgenie-escalation] example needs name + rules");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-opsgenie-escalation] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.OPSGENIE_API_KEY;
if (dryRun || !apiKey) {
  console.error(
    `[branch-drift-opsgenie-escalation] dry-run OK — would attach escalation=${escalation.name}${apiKey ? "" : " (set OPSGENIE_API_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-opsgenie-escalation] spike: escalation payload validated");
