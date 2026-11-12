#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-linear-label-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_BRANCH_DRIFT_LINEAR_LABEL_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-linear-label-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (!sync.issue_id || !sync.labels?.length) {
  console.error("[branch-drift-linear-label-sync] example needs issue_id + labels[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-linear-label-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.LINEAR_API_KEY;
if (dryRun || !apiKey) {
  console.error(
    `[branch-drift-linear-label-sync] dry-run OK — issue=${sync.issue_id} labels=${sync.labels.join(",")}${apiKey ? "" : " (set LINEAR_API_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-linear-label-sync] spike: Linear label sync payload validated");
