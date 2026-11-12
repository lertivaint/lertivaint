#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-gitlab.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_GITLAB_ISSUE;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-gitlab] missing example");
  process.exit(1);
}

const issue = JSON.parse(readFileSync(examplePath, "utf8"));
if (!issue.title || !issue.labels) {
  console.error("[branch-drift-gitlab] example needs title + labels");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-gitlab] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const token = process.env.GITLAB_API_TOKEN;
const projectId = process.env.GITLAB_PROJECT_ID;
if (dryRun || !token || !projectId) {
  console.error(
    `[branch-drift-gitlab] dry-run OK — would open issue title=${issue.title}${token && projectId ? "" : " (set GITLAB_API_TOKEN + GITLAB_PROJECT_ID)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-gitlab] spike: GitLab issue payload validated");
