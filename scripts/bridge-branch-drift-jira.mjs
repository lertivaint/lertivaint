#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-jira.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_JIRA_ISSUE;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-jira] missing example");
  process.exit(1);
}

const issue = JSON.parse(readFileSync(examplePath, "utf8"));
if (!issue.summary || !issue.issuetype) {
  console.error("[branch-drift-jira] example needs summary + issuetype");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-jira] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const baseUrl = process.env.JIRA_BASE_URL;
const apiToken = process.env.JIRA_API_TOKEN;
if (dryRun || !baseUrl || !apiToken) {
  console.error(
    `[branch-drift-jira] dry-run OK — would create ${issue.issuetype} summary=${issue.summary}${baseUrl && apiToken ? "" : " (set JIRA_BASE_URL + JIRA_API_TOKEN)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-jira] spike: Jira issue payload validated");
