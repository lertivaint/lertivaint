#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const bridge = readFileSync(
  "crates/lertiva-bridge/src/branch_drift_gitlab_mr_label_sync.rs",
  "utf8"
);
if (!bridge.includes("branch_drift_gitlab_mr_label_sync_enabled")) {
  console.error("[verify-branch-drift-gitlab-mr-label-sync] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-gitlab-mr-label-sync.mjs")) {
  console.error("[verify-branch-drift-gitlab-mr-label-sync] bridge script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/branch-drift-gitlab-mr-label-sync.example.json")) {
  console.error("[verify-branch-drift-gitlab-mr-label-sync] example missing");
  process.exit(1);
}

console.log("[verify-branch-drift-gitlab-mr-label-sync] OK");
