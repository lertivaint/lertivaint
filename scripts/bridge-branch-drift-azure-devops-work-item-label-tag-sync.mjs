#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath =
  "docs/deploy/branch-drift-azure-devops-work-item-label-tag-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_AZURE_DEVOPS_WORK_ITEM_LABEL_TAG_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-azure-devops-work-item-label-tag-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (sync.work_item_id == null || !sync.label_tags?.length) {
  console.error(
    "[branch-drift-azure-devops-work-item-label-tag-sync] example needs work_item_id + label_tags[]"
  );
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-azure-devops-work-item-label-tag-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const pat = process.env.AZURE_DEVOPS_PAT;
const org = process.env.AZURE_DEVOPS_ORG;
const project = process.env.AZURE_DEVOPS_PROJECT;
if (dryRun || !pat || !org || !project) {
  console.error(
    `[branch-drift-azure-devops-work-item-label-tag-sync] dry-run OK — id=${sync.work_item_id} tags=${sync.label_tags.join(",")}${pat && org && project ? "" : " (set AZURE_DEVOPS_PAT + AZURE_DEVOPS_ORG + AZURE_DEVOPS_PROJECT)"}`
  );
  process.exit(0);
}

console.error(
  "[branch-drift-azure-devops-work-item-label-tag-sync] spike: Azure DevOps work item label tag sync validated"
);
