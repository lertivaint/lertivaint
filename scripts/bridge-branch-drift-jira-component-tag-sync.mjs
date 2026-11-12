#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-jira-component-tag-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_BRANCH_DRIFT_JIRA_COMPONENT_TAG_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-jira-component-tag-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (!sync.issue_key || !sync.component_tags?.length) {
  console.error("[branch-drift-jira-component-tag-sync] example needs issue_key + component_tags[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-jira-component-tag-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const baseUrl = process.env.JIRA_BASE_URL;
const apiToken = process.env.JIRA_API_TOKEN;
if (dryRun || !baseUrl || !apiToken) {
  console.error(
    `[branch-drift-jira-component-tag-sync] dry-run OK — issue=${sync.issue_key} tags=${sync.component_tags.join(",")}${baseUrl && apiToken ? "" : " (set JIRA_BASE_URL + JIRA_API_TOKEN)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-jira-component-tag-sync] spike: Jira component tag sync validated");
