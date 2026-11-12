#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-newrelic-issue.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_NEWRELIC_ISSUE;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-newrelic-issue] missing example");
  process.exit(1);
}

const issue = JSON.parse(readFileSync(examplePath, "utf8"));
if (!issue.title || !issue.priority) {
  console.error("[branch-drift-newrelic-issue] example needs title + priority");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-newrelic-issue] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.NEW_RELIC_API_KEY;
const accountId = process.env.NEW_RELIC_ACCOUNT_ID;
if (dryRun || !apiKey || !accountId) {
  console.error(
    `[branch-drift-newrelic-issue] dry-run OK — would open issue title=${issue.title}${apiKey && accountId ? "" : " (set NEW_RELIC_API_KEY + NEW_RELIC_ACCOUNT_ID)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-newrelic-issue] spike: New Relic issue payload validated");
