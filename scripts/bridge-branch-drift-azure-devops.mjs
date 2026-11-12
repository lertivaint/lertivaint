#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-azure-devops.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_AZURE_DEVOPS_WORK_ITEM;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-azure-devops] missing example");
  process.exit(1);
}

const workItem = JSON.parse(readFileSync(examplePath, "utf8"));
if (!workItem.title || !workItem.type) {
  console.error("[branch-drift-azure-devops] example needs title + type");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-azure-devops] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const pat = process.env.AZURE_DEVOPS_PAT;
const org = process.env.AZURE_DEVOPS_ORG;
const project = process.env.AZURE_DEVOPS_PROJECT;
if (dryRun || !pat || !org || !project) {
  console.error(
    `[branch-drift-azure-devops] dry-run OK — would create work item type=${workItem.type}${pat && org && project ? "" : " (set AZURE_DEVOPS_PAT + AZURE_DEVOPS_ORG + AZURE_DEVOPS_PROJECT)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-azure-devops] spike: work item payload validated");
