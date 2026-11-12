#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-jira-component-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_BRANCH_DRIFT_JIRA_COMPONENT_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-jira-component-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (!sync.issue_key || !sync.components?.length) {
  console.error("[branch-drift-jira-component-sync] example needs issue_key + components[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-jira-component-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const baseUrl = process.env.JIRA_BASE_URL;
const apiToken = process.env.JIRA_API_TOKEN;
if (dryRun || !baseUrl || !apiToken) {
  console.error(
    `[branch-drift-jira-component-sync] dry-run OK — issue=${sync.issue_key} components=${sync.components.join(",")}${baseUrl && apiToken ? "" : " (set JIRA_BASE_URL + JIRA_API_TOKEN)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-jira-component-sync] spike: Jira component sync payload validated");
