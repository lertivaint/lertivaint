#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-newrelic-deployment-marker.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_NEWRELIC_DEPLOYMENT_MARKER;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-newrelic-deployment-marker] missing example");
  process.exit(1);
}

const deployment = JSON.parse(readFileSync(examplePath, "utf8"));
if (!deployment.deployment_id || !deployment.revision) {
  console.error(
    "[branch-drift-newrelic-deployment-marker] example needs deployment_id + revision"
  );
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-newrelic-deployment-marker] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.NEW_RELIC_API_KEY;
const accountId = process.env.NEW_RELIC_ACCOUNT_ID;
if (dryRun || !apiKey || !accountId) {
  console.error(
    `[branch-drift-newrelic-deployment-marker] dry-run OK — id=${deployment.deployment_id}${apiKey && accountId ? "" : " (set NEW_RELIC_API_KEY + NEW_RELIC_ACCOUNT_ID)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-newrelic-deployment-marker] spike: deployment marker payload validated");
