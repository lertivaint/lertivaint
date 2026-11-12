#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-linear.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_LINEAR_WEBHOOK;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-linear] missing example");
  process.exit(1);
}

const payload = JSON.parse(readFileSync(examplePath, "utf8"));
if (!payload.title || !payload.team_id) {
  console.error("[branch-drift-linear] example needs title + team_id");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-linear] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const webhookUrl = process.env.LINEAR_WEBHOOK_URL;
const apiKey = process.env.LINEAR_API_KEY;
if (dryRun || !webhookUrl || !apiKey) {
  console.error(
    `[branch-drift-linear] dry-run OK — would open issue title=${payload.title}${webhookUrl && apiKey ? "" : " (set LINEAR_WEBHOOK_URL + LINEAR_API_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-linear] spike: Linear issue payload validated");
