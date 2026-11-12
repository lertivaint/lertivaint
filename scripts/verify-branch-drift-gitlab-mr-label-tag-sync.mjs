#!/usr/bin/env node
import { existsSync } from "node:fs";

if (!existsSync("crates/lertiva-bridge/src/branch_drift_gitlab_mr_label_tag_sync.rs")) {
  console.error("[verify-branch-drift-gitlab-mr-label-tag-sync] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-gitlab-mr-label-tag-sync.mjs")) {
  console.error("[verify-branch-drift-gitlab-mr-label-tag-sync] bridge script missing");
  process.exit(1);
}

if (!existsSync("docs/deploy/branch-drift-gitlab-mr-label-tag-sync.example.json")) {
  console.error("[verify-branch-drift-gitlab-mr-label-tag-sync] example missing");
  process.exit(1);
}

console.log("[verify-branch-drift-gitlab-mr-label-tag-sync] OK");
