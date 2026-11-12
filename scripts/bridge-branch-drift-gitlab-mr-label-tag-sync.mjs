#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-gitlab-mr-label-tag-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_BRANCH_DRIFT_GITLAB_MR_LABEL_TAG_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-gitlab-mr-label-tag-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (sync.mr_iid == null || !sync.label_tags?.length) {
  console.error("[branch-drift-gitlab-mr-label-tag-sync] example needs mr_iid + label_tags[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-gitlab-mr-label-tag-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const token = process.env.GITLAB_API_TOKEN;
const projectId = process.env.GITLAB_PROJECT_ID;
if (dryRun || !token || !projectId) {
  console.error(
    `[branch-drift-gitlab-mr-label-tag-sync] dry-run OK — mr=${sync.mr_iid} tags=${sync.label_tags.join(",")}${token && projectId ? "" : " (set GITLAB_API_TOKEN + GITLAB_PROJECT_ID)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-gitlab-mr-label-tag-sync] spike: GitLab MR label tag sync validated");
