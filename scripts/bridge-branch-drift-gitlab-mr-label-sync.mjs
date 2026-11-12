#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-gitlab-mr-label-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_BRANCH_DRIFT_GITLAB_MR_LABEL_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-gitlab-mr-label-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (sync.mr_iid == null || !sync.labels?.length) {
  console.error("[branch-drift-gitlab-mr-label-sync] example needs mr_iid + labels[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-gitlab-mr-label-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const token = process.env.GITLAB_API_TOKEN;
const projectId = process.env.GITLAB_PROJECT_ID;
if (dryRun || !token || !projectId) {
  console.error(
    `[branch-drift-gitlab-mr-label-sync] dry-run OK — mr=${sync.mr_iid} labels=${sync.labels.join(",")}${token && projectId ? "" : " (set GITLAB_API_TOKEN + GITLAB_PROJECT_ID)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-gitlab-mr-label-sync] spike: GitLab MR label sync payload validated");
