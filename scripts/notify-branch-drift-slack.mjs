#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-slack-webhook.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_SLACK_WEBHOOK;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-slack] missing example");
  process.exit(1);
}

const payload = JSON.parse(readFileSync(examplePath, "utf8"));
if (!payload.text && !payload.blocks) {
  console.error("[branch-drift-slack] example needs text or blocks");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-slack] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const webhook = process.env.LERTIVAINT_SLACK_WEBHOOK_URL;
if (dryRun || !webhook?.startsWith("https://")) {
  console.error(
    `[branch-drift-slack] dry-run OK — would POST drift notification${webhook ? "" : " (set LERTIVAINT_SLACK_WEBHOOK_URL)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-slack] spike: webhook payload validated for POST");
